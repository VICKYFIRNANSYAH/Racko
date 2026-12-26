// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Copy, move and delete on a thread of their own. Nothing is ever overwritten, and delete means
//! the Recycle Bin or Trash.

use crate::history::Undo;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};

pub enum Job {
    Copy(Vec<PathBuf>, PathBuf),
    Move(Vec<PathBuf>, PathBuf),
    Trash(Vec<PathBuf>),
    Undo(Undo),
    /// (archive, folder inside it, or "" for all), into, password
    Extract(Vec<(PathBuf, String)>, PathBuf, String),
    /// sources, the new .zip or .7z
    Compress(Vec<PathBuf>, PathBuf),
    /// files inside an archive, to be made real files in a temporary folder
    TakeOut(Vec<PathBuf>, After),
}

/// What the files taken out of an archive are wanted for.
#[derive(Clone, Copy)]
pub enum After {
    Open,
    Clipboard,
}

#[derive(Default)]
pub struct Progress {
    pub files: AtomicU64,
    pub bytes: AtomicU64,
    pub cancel: AtomicBool,
    pub pause: AtomicBool,
    /// bytes the job will handle in all; 0 while that is not known
    pub total: AtomicU64,
    /// the same in items, for jobs that are not about bytes
    pub items: AtomicU64,
    /// the name of what is being worked on
    pub current: Mutex<String>,
}

impl Progress {
    /// Waits while paused; true once cancelled.
    pub fn stopped(&self) -> bool {
        while self.pause.load(Ordering::Relaxed) && !self.cancel.load(Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        self.cancel.load(Ordering::Relaxed)
    }

    pub fn working_on(&self, path: &Path) {
        if let (Ok(mut current), Some(name)) = (self.current.lock(), path.file_name()) {
            *current = name.to_string_lossy().into_owned();
        }
    }
}

/// How many bytes are in the files at and under `path`. Links count for nothing.
pub fn bytes_in(path: &Path, progress: &Progress) -> u64 {
    if crate::device::is(path) {
        return crate::device::size(path, progress);
    }
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        // inside an archive
        return crate::archive::split(path).map_or(0, |(file, inner)| crate::archive::size(&file, &inner));
    };
    if !meta.is_dir() {
        return if meta.is_file() { meta.len() } else { 0 };
    }
    let mut total = 0;
    for item in std::fs::read_dir(path).into_iter().flatten().flatten() {
        if progress.stopped() {
            break;
        }
        total += bytes_in(&item.path(), progress);
    }
    total
}

/// Whether both are on the same drive, where moving is only a change of name.
#[cfg(windows)]
pub fn same_volume(a: &Path, b: &Path) -> bool {
    let drive = |p: &Path| std::path::absolute(p).ok()?.components().next().map(|c| c.as_os_str().to_string_lossy().to_lowercase());
    drive(a) == drive(b)
}

#[cfg(unix)]
pub fn same_volume(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    // inside an archive: the archive's own drive
    let device = |p: &Path| p.ancestors().find_map(|p| std::fs::symlink_metadata(p).ok()).map(|m| m.dev());
    device(a) == device(b)
}

/// What a job reads and changes, to tell which jobs may run side by side.
#[derive(Default)]
pub struct Uses {
    reads: Vec<PathBuf>,
    /// what will be gone from where it is
    removes: Vec<PathBuf>,
    /// the folder new things appear in
    into: Option<PathBuf>,
    /// runs on its own
    alone: bool,
}

impl Job {
    pub fn uses(&self) -> Uses {
        let mut uses = Uses::default();
        match self {
            Job::Copy(from, into) => (uses.reads, uses.into) = (from.clone(), Some(into.clone())),
            Job::Move(from, into) => (uses.removes, uses.into) = (from.clone(), Some(into.clone())),
            Job::Trash(paths) => uses.removes = paths.clone(),
            Job::Undo(_) => uses.alone = true,
            Job::Extract(wanted, into, _) => (uses.reads, uses.into) = (wanted.iter().map(|w| w.0.clone()).collect(), Some(into.clone())),
            Job::Compress(from, target) => (uses.reads, uses.into) = (from.clone(), target.parent().map(Path::to_path_buf)),
            Job::TakeOut(paths, _) => uses.reads = paths.clone(),
        }
        uses
    }
}

impl Uses {
    /// Whether one of the two could pull the ground from under the other.
    pub fn clashes(&self, other: &Uses) -> bool {
        let over = |a: &Path, b: &Path| a.starts_with(b) || b.starts_with(a);
        let harms = |a: &Uses, b: &Uses| {
            // takes away what the other works with, or the folder it works in
            a.removes.iter().any(|gone| b.reads.iter().chain(&b.removes).any(|p| over(gone, p)) || b.into.as_ref().is_some_and(|into| into.starts_with(gone)))
                // adds to a folder while the other is reading it through
                || a.into.as_ref().is_some_and(|into| b.reads.iter().any(|p| into.starts_with(p)))
        };
        self.alone || other.alone || harms(self, other) || harms(other, self)
    }
}

/// Names that running jobs are about to create, so that no two pick the same one.
static CLAIMED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// A free name, held for as long as this lives.
pub struct Claim(PathBuf);

impl std::ops::Deref for Claim {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        if let Ok(mut claimed) = CLAIMED.lock() {
            if let Some(at) = claimed.iter().position(|p| *p == self.0) {
                claimed.swap_remove(at);
            }
        }
    }
}

/// Like `free_name`, and nobody else gets the same answer while the claim is held.
pub fn claim(dir: &Path, name: &str, is_dir: bool) -> Claim {
    let mut claimed = CLAIMED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let path = unused(dir, name, is_dir, |p| claimed.contains(p));
    claimed.push(path.clone());
    Claim(path)
}

pub struct Report {
    /// one line per item that failed
    pub errors: Vec<String>,
    pub undo: Option<Undo>,
    /// what of an `Extract` asked for a (different) password
    pub locked: Vec<(PathBuf, String)>,
    pub taken_out: Option<(After, Vec<PathBuf>)>,
    /// where an `Extract` was putting things
    pub into: Option<PathBuf>,
}

pub struct Running {
    pub progress: Arc<Progress>,
    pub done: Receiver<Report>,
}

pub fn start(job: Job, wake: impl Fn() + Send + 'static) -> Running {
    let progress = Arc::new(Progress::default());
    let (tx, done) = channel::<Report>();
    let shared = progress.clone();
    std::thread::spawn(move || {
        let _ = tx.send(run(job, &shared));
        wake();
    });
    Running { progress, done }
}

pub fn run(job: Job, progress: &Progress) -> Report {
    let mut errors = Vec::new();
    let mut locked = Vec::new();
    let mut taken_out = None;
    let mut extract_into = None;
    let undo = match job {
        Job::Trash(paths) => {
            let since = std::time::SystemTime::now();
            let mut gone = Vec::new();
            progress.items.store(paths.len() as u64, Ordering::Relaxed);
            for p in paths {
                if progress.stopped() {
                    break;
                }
                progress.working_on(&p);
                match trash::delete(&p) {
                    Ok(()) => {
                        progress.files.fetch_add(1, Ordering::Relaxed);
                        gone.push(p);
                    }
                    Err(e) => errors.push(format!("{}: {e}", p.display())),
                }
            }
            (!gone.is_empty()).then_some(Undo::Trashed(gone, since))
        }
        Job::Copy(sources, into) => {
            progress.total.store(sources.iter().map(|s| bytes_in(s, progress)).sum(), Ordering::Relaxed);
            let made: Vec<_> = transfer(&sources, &into, false, progress, &mut errors).into_iter().map(|p| p.to).collect();
            (!made.is_empty()).then_some(Undo::Copied(made))
        }
        Job::Move(sources, into) => {
            // only what goes to another drive has bytes to carry
            progress.total.store(sources.iter().filter(|s| !same_volume(s, &into)).map(|s| bytes_in(s, progress)).sum(), Ordering::Relaxed);
            progress.items.store(sources.len() as u64, Ordering::Relaxed);
            // what came out of an archive is still in there too: undo removes it, not moves it back
            let (unpacked, moved): (Vec<_>, Vec<_>) = transfer(&sources, &into, true, progress, &mut errors).into_iter().partition(|p| p.unpacked);
            if !moved.is_empty() {
                Some(Undo::Moved(moved.into_iter().map(|p| (p.from, p.to)).collect()))
            } else {
                (!unpacked.is_empty()).then(|| Undo::Copied(unpacked.into_iter().map(|p| p.to).collect()))
            }
        }
        Job::Extract(wanted, into, password) => {
            let mut made = Vec::new();
            progress.total.store(wanted.iter().map(|(file, inner)| crate::archive::size(file, inner)).sum(), Ordering::Relaxed);
            extract_into = Some(into.clone());
            for (file, inner) in wanted {
                if progress.stopped() {
                    break;
                }
                let result = if inner.is_empty() {
                    crate::archive::extract_all(&file, &into, &password, progress).map(|folder| vec![folder])
                } else {
                    crate::archive::extract(&file, &inner, &into, &password, progress)
                };
                match result {
                    Ok(new) => made.extend(new),
                    Err(e) => {
                        errors.push(format!("{}: {e}", file.display()));
                        // the library's message only: a path may say "password" too
                        if e.to_string().to_lowercase().contains("password") {
                            locked.push((file, inner));
                        }
                    }
                }
            }
            (!made.is_empty()).then_some(Undo::Copied(made))
        }
        Job::TakeOut(paths, after) => {
            let mut out = Vec::new();
            progress.total.store(paths.iter().map(|p| bytes_in(p, progress)).sum(), Ordering::Relaxed);
            for p in paths {
                if progress.stopped() {
                    break;
                }
                match take_out(&p, progress) {
                    Ok(new) => out.extend(new),
                    Err(e) => errors.push(format!("{}: {e}", p.display())),
                }
            }
            if !progress.stopped() && !out.is_empty() {
                taken_out = Some((after, out));
            }
            None
        }
        Job::Compress(sources, target) => {
            // the name may have gone to another job since it was asked for
            let name = target.file_name().map_or_else(Default::default, |n| n.to_string_lossy().into_owned());
            let target = claim(target.parent().unwrap_or(&target), &name, false);
            match crate::archive::compress(&sources, &target, progress) {
                Ok(()) => Some(Undo::Copied(vec![target.to_path_buf()])),
                Err(e) => {
                    errors.push(format!("{}: {e}", target.display()));
                    None
                }
            }
        }
        Job::Undo(undo) => {
            errors = crate::history::apply(undo);
            None
        }
    };
    Report { errors, undo, locked, taken_out, into: extract_into }
}

/// A file inside an archive as a real file in a temporary folder of its own.
fn take_out(path: &Path, progress: &Progress) -> io::Result<Option<PathBuf>> {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join("racko-open").join(stamp.to_string());
    std::fs::create_dir_all(&dir)?;
    if crate::device::is(path) {
        return crate::device::download(path, &dir, progress).map(Some);
    }
    let (file, inner) = crate::archive::split(path).ok_or_else(|| io::Error::other("not in an archive"))?;
    Ok(crate::archive::extract(&file, &inner, &dir, "", progress)?.pop())
}

struct Arrived {
    from: PathBuf,
    to: PathBuf,
    /// taken out of an archive, so the source is still there
    unpacked: bool,
}

fn transfer(sources: &[PathBuf], into: &Path, moving: bool, progress: &Progress, errors: &mut Vec<String>) -> Vec<Arrived> {
    let mut done = Vec::new();
    for src in sources {
        if progress.stopped() {
            break;
        }
        match transfer_one(src, into, moving, progress) {
            Ok(Some((to, unpacked))) => done.push(Arrived { from: src.clone(), to, unpacked }),
            Ok(None) => {}
            Err(e) => errors.push(format!("{}: {e}", src.display())),
        }
    }
    done
}

/// (new place, whether it was unpacked); `None` when there was nothing to do.
fn transfer_one(src: &Path, into: &Path, moving: bool, progress: &Progress) -> io::Result<Option<(PathBuf, bool)>> {
    let name = src.file_name().ok_or_else(|| io::Error::other("a drive cannot be copied"))?;
    // onto or off a phone: always a copy, the source stays where it is
    if crate::device::is(into) {
        progress.working_on(src);
        return crate::device::upload(src, into).map(|()| None);
    }
    if crate::device::is(src) {
        return crate::device::download(src, into, progress).map(|to| Some((to, true)));
    }
    // out of an archive: that is unpacking, and the archive stays as it is
    if std::fs::symlink_metadata(src).is_err() {
        if let Some((file, inner)) = crate::archive::split(src) {
            return Ok(crate::archive::extract(&file, &inner, into, "", progress)?.pop().map(|to| (to, true)));
        }
    }
    let meta = std::fs::symlink_metadata(src)?;
    if meta.is_dir() && into.canonicalize()?.starts_with(src.canonicalize()?) {
        return Err(io::Error::other("a folder cannot go into itself"));
    }
    if moving && src.parent() == Some(into) {
        return Ok(None);
    }
    let dst = claim(into, &name.to_string_lossy(), meta.is_dir());
    if moving {
        move_to(src, &dst, progress)?;
    } else {
        copy_new(src, &dst, progress)?;
    }
    Ok(Some((dst.to_path_buf(), false)))
}

/// Copies to a place that does not exist yet, leaving nothing behind if it fails.
fn copy_new(src: &Path, dst: &Path, progress: &Progress) -> io::Result<()> {
    let meta = std::fs::symlink_metadata(src)?;
    if !meta.is_dir() {
        // a single file or link arrives whole or not at all
        return copy_tree(src, dst, progress);
    }
    // fails if something is there, so what is removed below is only ever our own
    std::fs::create_dir(dst)?;
    fill(src, dst, progress)
        .map(|()| crate::copy::folder_times(&meta, dst))
        .inspect_err(|_| {
            let _ = std::fs::remove_dir_all(dst);
        })
}

fn fill(src: &Path, dst: &Path, progress: &Progress) -> io::Result<()> {
    for item in std::fs::read_dir(src)? {
        let item = item?;
        copy_tree(&item.path(), &dst.join(item.file_name()), progress)?;
    }
    Ok(())
}

fn move_to(src: &Path, dst: &Path, progress: &Progress) -> io::Result<()> {
    match std::fs::rename(src, dst) {
        Ok(()) => {
            progress.files.fetch_add(1, Ordering::Relaxed);
            return Ok(());
        }
        // another drive: copy, then remove the original
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => {}
        Err(e) => return Err(e),
    }
    let dir = std::fs::symlink_metadata(src)?.is_dir();
    copy_new(src, dst, progress)?;
    // only a complete copy gets here
    if dir {
        std::fs::remove_dir_all(src)
    } else {
        std::fs::remove_file(src)
    }
}

/// Moves to a known place, for rename and undo. Never onto something else.
pub fn relocate(from: &Path, to: &Path) -> io::Result<()> {
    if from == to {
        return Ok(());
    }
    if taken(from, to) {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "already exists"));
    }
    move_to(from, to, &Progress::default())
}

/// Whether moving `from` to `to` would land on something other than `from` itself.
fn taken(from: &Path, to: &Path) -> bool {
    if std::fs::symlink_metadata(to).is_err() {
        return false;
    }
    // Windows and macOS find "a" when asked for "A". That is `from` itself only when the folder
    // lists no "A" of its own; where case matters, "a" and "A" can both be there.
    let lower = |p: &Path| p.file_name().map(|n| n.to_string_lossy().to_lowercase());
    if from.parent() != to.parent() || lower(from) != lower(to) {
        return true;
    }
    let listed = |dir: &Path| Ok::<_, io::Error>(std::fs::read_dir(dir)?.flatten().any(|i| Some(i.file_name().as_os_str()) == to.file_name()));
    to.parent().is_none_or(|dir| listed(dir).unwrap_or(true))
}

fn copy_tree(src: &Path, dst: &Path, progress: &Progress) -> io::Result<()> {
    if progress.stopped() {
        return Err(io::Error::other("cancelled"));
    }
    let meta = std::fs::symlink_metadata(src)?;
    let kind = meta.file_type();
    if kind.is_symlink() {
        // the link itself, never what it points at
        copy_link(src, dst).map_err(|e| io::Error::other(format!("link not copied: {}: {e}", src.display())))?;
        progress.files.fetch_add(1, Ordering::Relaxed);
    } else if kind.is_dir() {
        std::fs::create_dir(dst)?;
        fill(src, dst, progress)?;
        crate::copy::folder_times(&meta, dst);
    } else {
        crate::copy::file(src, dst, progress)?;
        progress.files.fetch_add(1, Ordering::Relaxed);
    }
    Ok(())
}

#[cfg(unix)]
fn copy_link(src: &Path, dst: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(std::fs::read_link(src)?, dst)
}

/// Windows only allows this with Developer Mode or as administrator.
#[cfg(windows)]
fn copy_link(src: &Path, dst: &Path) -> io::Result<()> {
    use std::os::windows::fs::{symlink_dir, symlink_file, FileTypeExt};
    let to = std::fs::read_link(src)?;
    if std::fs::symlink_metadata(src)?.file_type().is_symlink_dir() {
        symlink_dir(to, dst)
    } else {
        symlink_file(to, dst)
    }
}

/// `name` in `dir`, or "name (2)", "name (3)"… if taken.
pub fn free_name(dir: &Path, name: &str, is_dir: bool) -> PathBuf {
    unused(dir, name, is_dir, |_| false)
}

fn unused(dir: &Path, name: &str, is_dir: bool, held: impl Fn(&PathBuf) -> bool) -> PathBuf {
    let taken = |p: &PathBuf| std::fs::symlink_metadata(p).is_ok() || held(p);
    let first = dir.join(name);
    if !taken(&first) {
        return first;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(dot) if dot > 0 && !is_dir => name.split_at(dot),
        _ => (name, ""),
    };
    (2..)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(|p| !taken(p))
        .expect("an unused number exists")
}

/// Whether `name` can be a file name here.
pub fn valid_name(name: &str) -> bool {
    let banned: &[char] = if cfg!(windows) { &['\\', '/', ':', '*', '?', '"', '<', '>', '|'] } else { &['/'] };
    !name.trim().is_empty() && name != "." && name != ".." && !name.contains(banned) && !name.contains('\0')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("racko-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn copy_and_move_never_overwrite() {
        let d = scratch("ops");
        std::fs::create_dir_all(d.join("a/sub")).unwrap();
        std::fs::create_dir(d.join("b")).unwrap();
        std::fs::write(d.join("a/sub/f.txt"), "new").unwrap();
        std::fs::create_dir(d.join("b/sub")).unwrap();
        std::fs::write(d.join("b/sub/f.txt"), "old").unwrap();
        let p = Progress::default();
        assert!(run(Job::Copy(vec![d.join("a/sub")], d.join("b")), &p).errors.is_empty());
        assert_eq!(std::fs::read_to_string(d.join("b/sub/f.txt")).unwrap(), "old");
        assert_eq!(std::fs::read_to_string(d.join("b/sub (2)/f.txt")).unwrap(), "new");
        assert!(run(Job::Move(vec![d.join("a/sub")], d.join("b")), &p).errors.is_empty());
        assert!(!d.join("a/sub").exists() && d.join("b/sub (3)/f.txt").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_folder_does_not_go_into_itself() {
        let d = scratch("self");
        std::fs::create_dir_all(d.join("a/b")).unwrap();
        for job in [Job::Copy(vec![d.join("a")], d.join("a/b")), Job::Move(vec![d.join("a")], d.join("a"))] {
            assert_eq!(run(job, &Progress::default()).errors.len(), 1);
        }
        assert!(d.join("a/b").exists() && !d.join("a/b/a").exists());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn jobs_side_by_side() {
        let path = |p: &str| PathBuf::from(p);
        let copy = Job::Copy(vec![path("a/big")], path("b")).uses();
        // more into the same folder, and deleting something else in it, do not get in the way
        for free in [Job::Copy(vec![path("a/big")], path("b")), Job::Trash(vec![path("b/other")]), Job::Move(vec![path("c/x")], path("b"))] {
            assert!(!copy.clashes(&free.uses()));
        }
        // taking away the source or the target, or adding to what is being read, waits
        for held in [Job::Move(vec![path("a/big")], path("c")), Job::Trash(vec![path("a")]), Job::Trash(vec![path("b")]), Job::Copy(vec![path("c/x")], path("a/big"))] {
            assert!(copy.clashes(&held.uses()) && held.uses().clashes(&copy));
        }
    }

    #[test]
    fn a_claimed_name_is_not_given_twice() {
        let d = scratch("claim");
        let first = claim(&d, "f.txt", false);
        let second = claim(&d, "f.txt", false);
        assert_eq!((&*first, &*second), (d.join("f.txt").as_path(), d.join("f (2).txt").as_path()));
        drop(first);
        assert_eq!(&*claim(&d, "f.txt", false), d.join("f.txt").as_path());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn names() {
        assert!(valid_name("report.pdf"));
        for bad in ["", "  ", ".", "..", "a/b"] {
            assert!(!valid_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn rename_never_replaces_another_file() {
        let d = scratch("rename");
        std::fs::write(d.join("a.txt"), "small").unwrap();
        std::fs::write(d.join("b.txt"), "other").unwrap();
        assert!(relocate(&d.join("a.txt"), &d.join("b.txt")).is_err());
        // where case matters "A.txt" can be a second file; elsewhere it is the same one
        if !d.join("A.txt").exists() {
            std::fs::write(d.join("A.txt"), "BIG").unwrap();
            assert!(relocate(&d.join("a.txt"), &d.join("A.txt")).is_err());
            assert_eq!(std::fs::read_to_string(d.join("A.txt")).unwrap(), "BIG");
            std::fs::remove_file(d.join("A.txt")).unwrap();
        }
        // a change of case alone, and no change at all
        relocate(&d.join("a.txt"), &d.join("A.txt")).unwrap();
        relocate(&d.join("A.txt"), &d.join("A.txt")).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("A.txt")).unwrap(), "small");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn links_are_copied_as_links() {
        use std::os::unix::fs::symlink;
        let d = scratch("link");
        std::fs::create_dir_all(d.join("a")).unwrap();
        std::fs::create_dir(d.join("out")).unwrap();
        std::fs::write(d.join("a/f"), "1").unwrap();
        symlink("f", d.join("a/near")).unwrap();
        symlink("nowhere", d.join("a/broken")).unwrap();
        let report = run(Job::Copy(vec![d.join("a"), d.join("a/near")], d.join("out")), &Progress::default());
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        for (link, to) in [("out/a/near", "f"), ("out/a/broken", "nowhere"), ("out/near", "f")] {
            assert_eq!(std::fs::read_link(d.join(link)).unwrap(), Path::new(to), "{link}");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn undoing_a_move_out_of_an_archive_removes_the_copy() {
        let d = scratch("unmove");
        std::fs::write(d.join("f.txt"), "1").unwrap();
        std::fs::create_dir(d.join("out")).unwrap();
        crate::archive::compress(&[d.join("f.txt")], &d.join("a.zip"), &Progress::default()).unwrap();
        let report = run(Job::Move(vec![d.join("a.zip").join("f.txt")], d.join("out")), &Progress::default());
        assert!(matches!(report.undo, Some(Undo::Copied(made)) if made == [d.join("out").join("f.txt")]));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn each_archive_gets_a_folder_of_its_own() {
        let d = scratch("many");
        std::fs::create_dir(d.join("out")).unwrap();
        std::fs::write(d.join("f.txt"), "1").unwrap();
        for name in ["one.zip", "two.7z"] {
            crate::archive::compress(&[d.join("f.txt")], &d.join(name), &Progress::default()).unwrap();
        }
        let wanted = vec![(d.join("one.zip"), String::new()), (d.join("two.7z"), String::new())];
        let report = run(Job::Extract(wanted, d.join("out"), String::new()), &Progress::default());
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert!(d.join("out/one/f.txt").is_file() && d.join("out/two/f.txt").is_file());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_locked_archive_leaves_nothing_behind_and_is_the_only_one_asked_again() {
        use std::io::Write;
        let d = scratch("locked");
        std::fs::create_dir(d.join("out")).unwrap();
        std::fs::write(d.join("f.txt"), "1").unwrap();
        crate::archive::compress(&[d.join("f.txt")], &d.join("open.zip"), &Progress::default()).unwrap();

        let mut zip = zip::ZipWriter::new(std::fs::File::create(d.join("locked.zip")).unwrap());
        zip.start_file("f.txt", zip::write::SimpleFileOptions::default().with_aes_encryption(zip::AesMode::Aes256, "secret")).unwrap();
        zip.write_all(b"secret text").unwrap();
        zip.finish().unwrap();

        let mut seven = sevenz_rust2::ArchiveWriter::new(std::fs::File::create(d.join("sealed.7z")).unwrap()).unwrap();
        seven.set_content_methods(vec![sevenz_rust2::encoder_options::AesEncoderOptions::new("secret".into()).into(), sevenz_rust2::encoder_options::Lzma2Options::default().into()]);
        let entry = sevenz_rust2::ArchiveEntry::from_path(d.join("f.txt"), "f.txt".to_string());
        seven.push_archive_entry(entry, Some(std::fs::File::open(d.join("f.txt")).unwrap())).unwrap();
        seven.finish().unwrap();

        for locked in ["locked.zip", "sealed.7z"] {
            for password in ["", "wrong"] {
                let wanted = vec![(d.join("open.zip"), String::new()), (d.join(locked), String::new())];
                let report = run(Job::Extract(wanted, d.join("out"), password.into()), &Progress::default());
                assert_eq!(report.locked, [(d.join(locked), String::new())], "{locked} {password:?}: {:?}", report.errors);
                let left: Vec<_> = std::fs::read_dir(d.join("out")).unwrap().map(|i| i.unwrap().file_name()).collect();
                assert_eq!(left, ["open"], "{locked} {password:?}");
                std::fs::remove_dir_all(d.join("out/open")).unwrap();
            }
            let report = run(Job::Extract(vec![(d.join(locked), String::new())], d.join("out"), "secret".into()), &Progress::default());
            assert!(report.errors.is_empty(), "{:?}", report.errors);
            std::fs::remove_dir_all(d.join("out")).unwrap();
            std::fs::create_dir(d.join("out")).unwrap();
        }
        std::fs::remove_dir_all(&d).unwrap();
    }
}
