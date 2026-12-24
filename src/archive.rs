// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! ZIP and 7z both ways, RAR reading. An archive is browsed like a folder: a path such as
//! `C:\x\a.zip\docs` is the folder "docs" inside "a.zip".
//!
//! Names from an archive are never trusted: one that would leave the target folder is skipped,
//! and everything is unpacked into a fresh staging folder first, so nothing is overwritten.

use crate::fs::Entry;
use crate::ops::{claim, Progress};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::SystemTime;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Zip,
    SevenZ,
    Rar,
}

pub fn kind(path: &Path) -> Option<Kind> {
    match path.extension()?.to_string_lossy().to_lowercase().as_str() {
        "zip" => Some(Kind::Zip),
        "7z" => Some(Kind::SevenZ),
        "rar" => Some(Kind::Rar),
        _ => None,
    }
}

/// (archive file, folder inside it) when `path` is an archive or lies in one.
pub fn split(path: &Path) -> Option<(PathBuf, String)> {
    let file = path.ancestors().find(|a| kind(a).is_some() && a.is_file())?;
    let inner = path.strip_prefix(file).ok()?.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
    Some((file.to_path_buf(), inner))
}

/// An archive's name for an entry as a safe relative path, "a/b"; `None` if it would escape.
fn safe(name: &str) -> Option<String> {
    let name = name.replace('\\', "/");
    if name.starts_with('/') {
        return None;
    }
    let mut parts = Vec::new();
    for c in Path::new(&name).components() {
        match c {
            Component::Normal(p) => {
                let p = p.to_string_lossy();
                if cfg!(windows) && p.contains([':', '<', '>', '"', '|', '?', '*']) {
                    return None;
                }
                parts.push(p.into_owned());
            }
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

struct Item {
    name: String,
    dir: bool,
    size: u64,
    modified: Option<SystemTime>,
}

fn other(e: impl std::fmt::Display) -> io::Error {
    io::Error::other(e.to_string())
}

fn items(file: &Path) -> io::Result<Vec<Item>> {
    let mut out = Vec::new();
    let mut add = |name: &str, dir: bool, size: u64| {
        if let Some(name) = safe(name) {
            out.push(Item { name, dir, size, modified: None });
        }
    };
    match kind(file) {
        Some(Kind::Zip) => {
            let mut zip = zip::ZipArchive::new(File::open(file)?).map_err(other)?;
            for i in 0..zip.len() {
                // raw: the names can be read without the password
                let f = zip.by_index_raw(i).map_err(other)?;
                add(&f.name().map_err(other)?, f.is_dir(), f.size());
            }
        }
        Some(Kind::SevenZ) => {
            for f in sevenz_rust2::Archive::open(file).map_err(other)?.files {
                add(f.name(), f.is_directory(), f.size());
            }
        }
        Some(Kind::Rar) => {
            for f in unrar::Archive::new(file).open_for_listing().map_err(other)? {
                let f = f.map_err(other)?;
                add(&f.filename.to_string_lossy(), f.is_directory(), f.unpacked_size);
            }
        }
        None => return Err(other("not an archive")),
    }
    let modified = std::fs::metadata(file).and_then(|m| m.modified()).ok();
    out.iter_mut().for_each(|i| i.modified = modified);
    Ok(out)
}

/// What is directly inside `inner`.
pub fn list(file: &Path, inner: &str) -> io::Result<Vec<Entry>> {
    let prefix = if inner.is_empty() { String::new() } else { format!("{inner}/") };
    let mut found: BTreeMap<String, (bool, u64, Option<SystemTime>)> = BTreeMap::new();
    for item in items(file)? {
        let Some(rest) = item.name.strip_prefix(&prefix) else { continue };
        match rest.split_once('/') {
            // a folder an archive does not list by itself
            Some((dir, _)) => {
                found.entry(dir.to_string()).or_insert((true, 0, item.modified));
            }
            None => {
                found.insert(rest.to_string(), (item.dir, item.size, item.modified));
            }
        }
    }
    Ok(found.into_iter().map(|(name, (dir, size, modified))| Entry { key: name.to_lowercase(), name, dir, size, modified, hidden: false, cloud: 0 }).collect())
}

/// The bytes that unpacking `wanted` will write; 0 if that cannot be told.
pub fn size(file: &Path, wanted: &str) -> u64 {
    items(file).map_or(0, |all| all.iter().filter(|i| !i.dir && place(&i.name, wanted).is_some()).map(|i| i.size).sum())
}

/// Counts what is read through it, and lets the job be paused or cancelled in the middle of a
/// big file.
struct Counted<'a, R> {
    inner: R,
    progress: &'a Progress,
}

impl<R: Read> Read for Counted<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.progress.stopped() {
            return Err(other("cancelled"));
        }
        // never more than this between two looks at pause and cancel
        let most = buffer.len().min(1024 * 1024);
        let n = self.inner.read(&mut buffer[..most])?;
        self.progress.bytes.fetch_add(n as u64, Ordering::Relaxed);
        Ok(n)
    }
}

/// Where an entry goes: `None` if it is not wanted. With `wanted` "a/b", "a/b/c" lands at "b/c".
fn place(name: &str, wanted: &str) -> Option<PathBuf> {
    if wanted.is_empty() {
        return Some(PathBuf::from(name));
    }
    let base = wanted.rsplit_once('/').map_or(wanted, |p| p.1);
    match name.strip_prefix(wanted) {
        Some("") => Some(PathBuf::from(base)),
        Some(rest) => rest.strip_prefix('/').map(|r| Path::new(base).join(r)),
        None => None,
    }
}

fn write(staging: &Path, at: PathBuf, dir: bool, from: &mut dyn Read, progress: &Progress) -> io::Result<()> {
    let target = staging.join(at);
    if dir {
        return std::fs::create_dir_all(target);
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    progress.working_on(&target);
    // a second entry of the same name fails instead of replacing the first
    let mut file = File::create_new(target)?;
    let mut buffer = vec![0; 256 * 1024];
    loop {
        if progress.stopped() {
            return Err(other("cancelled"));
        }
        let n = from.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        io::Write::write_all(&mut file, &buffer[..n])?;
        progress.bytes.fetch_add(n as u64, Ordering::Relaxed);
    }
    progress.files.fetch_add(1, Ordering::Relaxed);
    Ok(())
}

fn unpack(file: &Path, wanted: &str, staging: &Path, password: &str, progress: &Progress) -> io::Result<()> {
    match kind(file) {
        Some(Kind::Zip) => {
            let mut zip = zip::ZipArchive::new(File::open(file)?).map_err(other)?;
            for i in 0..zip.len() {
                let (encrypted, link, name) = {
                    let f = zip.by_index_raw(i).map_err(other)?;
                    (f.encrypted(), f.is_symlink(), safe(&f.name().map_err(other)?))
                };
                let Some(at) = name.filter(|_| !link).and_then(|n| place(&n, wanted)) else { continue };
                let mut f = if encrypted { zip.by_index_decrypt(i, password.as_bytes()).map_err(other)? } else { zip.by_index(i).map_err(other)? };
                let dir = f.is_dir();
                write(staging, at, dir, &mut f, progress)?;
            }
        }
        Some(Kind::SevenZ) => {
            let mut reader = sevenz_rust2::ArchiveReader::open(file, sevenz_rust2::Password::from(password)).map_err(other)?;
            let mut failed = None;
            reader
                .for_each_entries(|entry, data| {
                    let Some(at) = safe(entry.name()).and_then(|n| place(&n, wanted)) else {
                        // solid archives: skipped data still has to be read past
                        io::copy(data, &mut io::sink())?;
                        return Ok(true);
                    };
                    failed = write(staging, at, entry.is_directory(), data, progress).err();
                    Ok(failed.is_none())
                })
                .map_err(other)?;
            if let Some(e) = failed {
                return Err(e);
            }
        }
        Some(Kind::Rar) => unpack_rar(file, wanted, staging, password, progress)?,
        None => return Err(other("not an archive")),
    }
    Ok(())
}

/// UnRAR places the files itself, under a folder it is given: its guard against writing through
/// a link from the archive is off when it is handed each full destination path instead. So a
/// part of an archive comes out with all its parent folders first, and is then lifted out.
fn unpack_rar(file: &Path, wanted: &str, staging: &Path, password: &str, progress: &Progress) -> io::Result<()> {
    let base = if wanted.is_empty() {
        staging.to_path_buf()
    } else {
        let base = claim(staging.parent().unwrap_or(staging), ".racko-rar", true);
        std::fs::create_dir(&*base)?;
        base.to_path_buf()
    };
    let result = (|| -> io::Result<()> {
        let mut archive = if password.is_empty() { unrar::Archive::new(file).open_for_processing() } else { unrar::Archive::with_password(file, password).open_for_processing() }.map_err(other)?;
        while let Some(header) = archive.read_header().map_err(other)? {
            if progress.stopped() {
                return Err(other("cancelled"));
            }
            let entry = header.entry();
            progress.working_on(&entry.filename);
            let take = safe(&entry.filename.to_string_lossy()).and_then(|n| place(&n, wanted)).is_some();
            archive = if take {
                if entry.is_file() {
                    progress.files.fetch_add(1, Ordering::Relaxed);
                    progress.bytes.fetch_add(entry.unpacked_size, Ordering::Relaxed);
                }
                header.extract_with_base(&base).map_err(other)?
            } else {
                header.skip().map_err(other)?
            };
        }
        drop_links(&base)?;
        if let (false, Some(at)) = (wanted.is_empty(), place(wanted, wanted)) {
            let from = base.join(wanted);
            if std::fs::symlink_metadata(&from).is_ok() {
                std::fs::rename(from, staging.join(at))?;
            }
        }
        Ok(())
    })();
    if base != staging {
        // only what this call made is in there
        let _ = std::fs::remove_dir_all(&base);
    }
    result
}

/// Links from an archive are left out: one could point anywhere.
fn drop_links(dir: &Path) -> io::Result<()> {
    let mut todo = vec![dir.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for item in std::fs::read_dir(dir)? {
            let item = item?;
            let kind = item.file_type()?;
            if kind.is_symlink() {
                // a link to a folder is removed as a folder on Windows
                std::fs::remove_file(item.path()).or_else(|_| std::fs::remove_dir(item.path()))?;
            } else if kind.is_dir() {
                todo.push(item.path());
            }
        }
    }
    Ok(())
}

/// Unpacks `wanted` (a path inside, "" for everything) into the folder `into` and returns what
/// appeared there. A taken name gets a number.
pub fn extract(file: &Path, wanted: &str, into: &Path, password: &str, progress: &Progress) -> io::Result<Vec<PathBuf>> {
    let staging = claim(into, ".racko-extract", true);
    std::fs::create_dir(&*staging)?;
    let result = unpack(file, wanted, &staging, password, progress).and_then(|()| {
        let mut made = Vec::new();
        for item in std::fs::read_dir(&*staging)? {
            let item = item?;
            let target = claim(into, &item.file_name().to_string_lossy(), item.file_type()?.is_dir());
            // never onto something that has appeared meanwhile
            crate::copy::put(&item.path(), &target)?;
            made.push(target.to_path_buf());
        }
        Ok(made)
    });
    // only what this call made is in there
    let _ = std::fs::remove_dir_all(&*staging);
    result
}

/// Unpacks everything into a new folder named after the archive, and returns that folder.
pub fn extract_all(file: &Path, into: &Path, password: &str, progress: &Progress) -> io::Result<PathBuf> {
    let name = file.file_stem().map_or_else(|| "archive".into(), |s| s.to_string_lossy().into_owned());
    let folder = claim(into, &name, true);
    std::fs::create_dir(&*folder)?;
    match extract(file, "", &folder, password, progress) {
        Ok(_) => Ok(folder.to_path_buf()),
        Err(e) => {
            // only if still empty
            let _ = std::fs::remove_dir(&*folder);
            Err(e)
        }
    }
}

/// Every file and folder under `sources`, with its name inside the new archive. Links are left out.
fn walk(sources: &[PathBuf]) -> io::Result<Vec<(PathBuf, String, bool)>> {
    let mut out = Vec::new();
    let mut todo: Vec<(PathBuf, String)> = sources.iter().filter_map(|s| Some((s.clone(), s.file_name()?.to_string_lossy().into_owned()))).collect();
    while let Some((path, name)) = todo.pop() {
        let kind = std::fs::symlink_metadata(&path)?.file_type();
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            for item in std::fs::read_dir(&path)? {
                let item = item?;
                todo.push((item.path(), format!("{name}/{}", item.file_name().to_string_lossy())));
            }
        }
        out.push((path, name, kind.is_dir()));
    }
    Ok(out)
}

/// Packs `sources` into the new file `target` (.zip or .7z).
pub fn compress(sources: &[PathBuf], target: &Path, progress: &Progress) -> io::Result<()> {
    let list = walk(sources)?;
    progress.total.store(list.iter().filter(|l| !l.2).map(|l| std::fs::metadata(&l.0).map_or(0, |m| m.len())).sum(), Ordering::Relaxed);
    if std::fs::symlink_metadata(target).is_ok() {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "already exists"));
    }
    // packed under a name of its own: a half made archive never carries the real one
    let part = crate::copy::part_for(target);
    let out = File::create_new(&part)?;
    let result = (|| -> io::Result<()> {
        let open = |path: &Path| {
            progress.working_on(path);
            Ok::<_, io::Error>(Counted { inner: File::open(path)?, progress })
        };
        let count = || progress.files.fetch_add(1, Ordering::Relaxed);
        if kind(target) == Some(Kind::SevenZ) {
            let mut writer = sevenz_rust2::ArchiveWriter::new(out).map_err(other)?;
            for (path, name, dir) in &list {
                if progress.stopped() {
                    return Err(other("cancelled"));
                }
                let entry = sevenz_rust2::ArchiveEntry::from_path(path, name.clone());
                writer.push_archive_entry(entry, if *dir { None } else { Some(open(path)?) }).map_err(other)?;
                if !*dir {
                    count();
                }
            }
            writer.finish()?;
        } else {
            let mut zip = zip::ZipWriter::new(out);
            let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).large_file(true);
            for (path, name, dir) in &list {
                if progress.stopped() {
                    return Err(other("cancelled"));
                }
                if *dir {
                    zip.add_directory(name.as_str(), options).map_err(other)?;
                } else {
                    zip.start_file(name.as_str(), options).map_err(other)?;
                    io::copy(&mut open(path)?, &mut zip)?;
                    count();
                }
            }
            zip.finish().map_err(other)?;
        }
        Ok(())
    })()
    .and_then(|()| crate::copy::put(&part, target));
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_escape_are_refused() {
        for bad in ["../x", "a/../../x", "/etc/passwd", "..\\x"] {
            assert_eq!(safe(bad), None, "{bad}");
        }
        assert_eq!(safe("a\\b/./c").as_deref(), Some("a/b/c"));
        assert_eq!(place("a/b/c", "a/b"), Some(Path::new("b").join("c")));
        assert_eq!(place("a/bc", "a/b"), None);
    }

    #[test]
    fn pack_browse_and_unpack() {
        for ext in ["zip", "7z"] {
            let d = std::env::temp_dir().join(format!("racko-test-{ext}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(d.join("src/sub")).unwrap();
            std::fs::write(d.join("src/sub/f.txt"), "hello").unwrap();
            let archive = d.join(format!("a.{ext}"));
            compress(&[d.join("src")], &archive, &Progress::default()).unwrap();
            assert_eq!(split(&archive.join("src").join("sub")), Some((archive.clone(), "src/sub".into())));
            let inside = list(&archive, "src/sub").unwrap();
            assert_eq!((inside.len(), inside[0].name.as_str(), inside[0].size), (1, "f.txt", 5));
            std::fs::create_dir_all(d.join("out/sub")).unwrap();
            let made = extract(&archive, "src/sub", &d.join("out"), "", &Progress::default()).unwrap();
            assert_eq!(made, [d.join("out").join("sub (2)")]);
            assert_eq!(std::fs::read_to_string(made[0].join("f.txt")).unwrap(), "hello");
            std::fs::remove_dir_all(&d).unwrap();
        }
    }

    // Just enough of the RAR5 format, stored without compression, to have archives to test with:
    // nothing here can write RAR otherwise.
    enum Rar<'a> {
        Dir(&'a str),
        File(&'a str, &'a str),
        /// name, target
        Link(&'a str, &'a str),
    }

    fn crc32(data: &[u8]) -> u32 {
        !data.iter().fold(!0u32, |c, &b| (0..8).fold(c ^ u32::from(b), |c, _| if c & 1 == 1 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 }))
    }

    fn vint(out: &mut Vec<u8>, mut n: u64) {
        while n >= 0x80 {
            out.push(n as u8 | 0x80);
            n >>= 7;
        }
        out.push(n as u8);
    }

    fn block(out: &mut Vec<u8>, header: &[u8]) {
        let mut sized = Vec::new();
        vint(&mut sized, header.len() as u64);
        sized.extend_from_slice(header);
        out.extend_from_slice(&crc32(&sized).to_le_bytes());
        out.extend_from_slice(&sized);
    }

    fn rar(path: &Path, entries: &[Rar]) {
        let mut out = b"Rar!\x1a\x07\x01\x00".to_vec();
        block(&mut out, &[1, 0, 0]);
        for e in entries {
            let (name, data, link, dir, attr) = match *e {
                Rar::Dir(n) => (n, "", None, true, 0o40755),
                Rar::File(n, d) => (n, d, None, false, 0o100644),
                Rar::Link(n, to) => (n, "", Some(to), false, 0o120777),
            };
            let mut extra = Vec::new();
            if let Some(to) = link {
                // record 5, redirection; 1 is a Unix symbolic link
                let mut record = vec![5, 1, 0];
                vint(&mut record, to.len() as u64);
                record.extend_from_slice(to.as_bytes());
                vint(&mut extra, record.len() as u64);
                extra.extend(record);
            }
            // a file header that has a data area, and maybe an extra area
            let mut h = vec![2, if extra.is_empty() { 2 } else { 3 }];
            if !extra.is_empty() {
                vint(&mut h, extra.len() as u64);
            }
            vint(&mut h, data.len() as u64);
            h.push(if dir { 1 } else { 4 });
            vint(&mut h, data.len() as u64);
            vint(&mut h, attr);
            if !dir {
                h.extend_from_slice(&crc32(data.as_bytes()).to_le_bytes());
            }
            h.extend([0, 1]);
            vint(&mut h, name.len() as u64);
            h.extend_from_slice(name.as_bytes());
            h.extend(extra);
            block(&mut out, &h);
            out.extend_from_slice(data.as_bytes());
        }
        block(&mut out, &[5, 0, 0]);
        std::fs::write(path, out).unwrap();
    }

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("racko-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("out")).unwrap();
        d
    }

    #[test]
    fn rar_all_or_one_folder() {
        let d = scratch("rar");
        let archive = d.join("a.rar");
        rar(&archive, &[Rar::Dir("top"), Rar::Dir("top/sub"), Rar::File("top/sub/f.txt", "hello"), Rar::File("top/other.txt", "no")]);
        assert_eq!(list(&archive, "top").unwrap().len(), 2);
        let all = extract_all(&archive, &d.join("out"), "", &Progress::default()).unwrap();
        assert_eq!(std::fs::read_to_string(all.join("top/sub/f.txt")).unwrap(), "hello");
        std::fs::remove_dir_all(all).unwrap();
        let made = extract(&archive, "top/sub", &d.join("out"), "", &Progress::default()).unwrap();
        assert_eq!(made, [d.join("out").join("sub")]);
        assert_eq!(std::fs::read_to_string(made[0].join("f.txt")).unwrap(), "hello");
        // no staging folder stays behind
        assert_eq!(std::fs::read_dir(d.join("out")).unwrap().count(), 1);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn rar_links_cannot_lead_out() {
        let d = scratch("rar-link");
        let outside = d.join("outside");
        std::fs::create_dir(&outside).unwrap();
        for (i, target) in [outside.to_str().unwrap(), "../../outside", "../outside", "."].into_iter().enumerate() {
            let archive = d.join(format!("{i}.rar"));
            rar(&archive, &[Rar::File("ok.txt", "1"), Rar::Link("door", target), Rar::File("door/evil.txt", "boo")]);
            // failing is fine, writing outside is not
            let made = extract_all(&archive, &d.join("out"), "", &Progress::default());
            assert!(std::fs::read_dir(&outside).unwrap().next().is_none(), "escaped through {target}");
            assert!(!d.join("evil.txt").exists() && !d.join("out/evil.txt").exists());
            if let Ok(folder) = made {
                assert!(folder.join("ok.txt").is_file());
                assert!(!std::fs::symlink_metadata(folder.join("door")).is_ok_and(|m| m.is_symlink()), "{target}");
            }
        }
        std::fs::remove_dir_all(&d).unwrap();
    }
}
