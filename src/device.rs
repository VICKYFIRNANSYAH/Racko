// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Phones and cameras on USB. They have no drive letter and no paths, so they get paths of our own,
//! `mtp:\<device>\<folder>…`, which only this module can follow. Windows only; elsewhere there are
//! no such paths, as Linux mounts a phone like any folder.
//!
//! Nothing on a device is ever deleted or renamed: it has no Recycle Bin.

use crate::fs::Entry;
use crate::ops::Progress;
use std::io;
use std::path::{Path, PathBuf};

pub const ROOT: &str = "mtp:";

/// A path on a phone or camera, or the list of them.
pub fn is(path: &Path) -> bool {
    cfg!(windows) && path.components().next().is_some_and(|c| c.as_os_str() == ROOT)
}

/// A name from a device as one that is safe on this computer.
#[cfg(any(windows, test))]
fn safe(name: &str) -> String {
    let clean: String = name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).collect();
    let clean = clean.trim_end_matches(['.', ' ']);
    if clean.is_empty() {
        "_".into()
    } else {
        clean.into()
    }
}

#[cfg(windows)]
pub use imp::{download, list, names, size, upload};

#[cfg(not(windows))]
mod none {
    use super::*;

    fn unsupported() -> io::Error {
        io::Error::from(io::ErrorKind::Unsupported)
    }

    pub fn names() -> Vec<String> {
        Vec::new()
    }

    pub fn list(_: &Path) -> io::Result<Vec<Entry>> {
        Err(unsupported())
    }

    pub fn size(_: &Path, _: &Progress) -> u64 {
        0
    }

    pub fn download(_: &Path, _: &Path, _: &Progress) -> io::Result<PathBuf> {
        Err(unsupported())
    }

    pub fn upload(_: &Path, _: &Path) -> io::Result<()> {
        Err(unsupported())
    }
}
#[cfg(not(windows))]
pub use none::{download, list, names, size, upload};

#[cfg(windows)]
mod imp {
    use super::*;
    use std::collections::HashMap;
    use std::io::Write;
    use std::sync::atomic::Ordering;
    use std::sync::{LazyLock, Mutex};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use windows::core::{Interface, HSTRING, PCWSTR, PWSTR};
    use windows::Win32::Storage::EnhancedStorage::{PKEY_DateModified, PKEY_FileName, PKEY_Size};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IStream, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::SystemServices::{SFGAO_FILESYSTEM, SFGAO_FOLDER, SFGAO_STREAM};
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, BHID_Stream, FileOperation, IEnumShellItems, IFileOperation, IShellItem, IShellItem2, SHCreateItemFromParsingName, SIGDN, SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY,
    };

    const THIS_PC: &str = "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}";

    /// What the shell calls each path seen so far, so that it is not searched for again.
    static SEEN: LazyLock<Mutex<HashMap<PathBuf, String>>> = LazyLock::new(Mutex::default);

    /// The shell needs COM on whichever thread asks.
    struct Com(bool);

    impl Com {
        fn new() -> Com {
            // SAFETY: paired with CoUninitialize below, and only when this call succeeded
            Com(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok())
        }
    }

    impl Drop for Com {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: undoes our own successful initialise
                unsafe { CoUninitialize() }
            }
        }
    }

    struct Item {
        item: IShellItem,
        name: String,
        dir: bool,
    }

    fn text(owned: windows::core::Result<PWSTR>) -> Option<String> {
        let p = owned.ok()?;
        // SAFETY: a string the shell allocated for us, freed right after reading
        unsafe {
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as *const _));
            s
        }
    }

    fn display(item: &IShellItem, how: SIGDN) -> Option<String> {
        // SAFETY: a live item
        text(unsafe { item.GetDisplayName(how) })
    }

    fn open(parsing: &str) -> io::Result<IShellItem> {
        // SAFETY: the string lives through the call
        unsafe { SHCreateItemFromParsingName(&HSTRING::from(parsing), None) }.map_err(io::Error::other)
    }

    fn children(folder: &IShellItem) -> io::Result<Vec<IShellItem>> {
        // SAFETY: COM calls on a live item
        let all: IEnumShellItems = unsafe { folder.BindToHandler(None, &BHID_EnumItems) }.map_err(io::Error::other)?;
        let mut out = Vec::new();
        loop {
            let mut batch: [Option<IShellItem>; 32] = std::array::from_fn(|_| None);
            let mut got = 0;
            // SAFETY: room for as many as are asked for
            unsafe { all.Next(&mut batch, Some(&mut got)) }.map_err(io::Error::other)?;
            if got == 0 {
                return Ok(out);
            }
            out.extend(batch.into_iter().flatten());
        }
    }

    /// The phones and cameras under This PC: folders with a device behind them and no file system.
    fn devices() -> Vec<Item> {
        let Ok(all) = open(THIS_PC).and_then(|pc| children(&pc)) else { return Vec::new() };
        all.into_iter()
            .filter_map(|item| {
                // SAFETY: a live item
                let attributes = unsafe { item.GetAttributes(SFGAO_FILESYSTEM) }.unwrap_or_default();
                if attributes.0 & SFGAO_FILESYSTEM.0 != 0 || !display(&item, SIGDN_DESKTOPABSOLUTEPARSING)?.contains(r"\\?\") {
                    return None;
                }
                let name = safe(&display(&item, SIGDN_NORMALDISPLAY)?);
                Some(Item { item, name, dir: true })
            })
            .collect()
    }

    fn inside(folder: &IShellItem) -> io::Result<Vec<Item>> {
        Ok(children(folder)?
            .into_iter()
            .filter_map(|item| {
                // the display name may leave out the extension, as Explorer is set to
                // SAFETY: a live item; the key is a constant
                let file = item.cast::<IShellItem2>().ok().and_then(|i| text(unsafe { i.GetString(&PKEY_FileName) }));
                let name = safe(&file.filter(|n| !n.is_empty()).or_else(|| display(&item, SIGDN_NORMALDISPLAY))?);
                // SAFETY: a live item
                let attributes = unsafe { item.GetAttributes(SFGAO_FOLDER | SFGAO_STREAM) }.unwrap_or_default();
                // a zip file is both; to us it is a file
                let dir = attributes.0 & SFGAO_FOLDER.0 != 0 && attributes.0 & SFGAO_STREAM.0 == 0;
                Some(Item { item, name, dir })
            })
            .collect())
    }

    fn remember(path: &Path, item: &IShellItem) {
        if let (Ok(mut seen), Some(parsing)) = (SEEN.lock(), display(item, SIGDN_DESKTOPABSOLUTEPARSING)) {
            seen.insert(path.to_path_buf(), parsing);
        }
    }

    /// The shell item a path of ours stands for.
    fn find(path: &Path) -> io::Result<IShellItem> {
        let known = SEEN.lock().ok().and_then(|seen| seen.get(path).cloned());
        if let Some(item) = known.and_then(|parsing| open(&parsing).ok()) {
            return Ok(item);
        }
        let name = path.file_name().and_then(|n| n.to_str()).ok_or(io::ErrorKind::NotFound)?;
        let parent = path.parent().ok_or(io::ErrorKind::NotFound)?;
        let among = if parent.as_os_str() == ROOT { devices() } else { inside(&find(parent)?)? };
        let found = among.into_iter().find(|i| i.name == name).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no longer on the device"))?;
        remember(path, &found.item);
        Ok(found.item)
    }

    fn entry(found: &Item) -> Entry {
        let details = found.item.cast::<IShellItem2>().ok();
        // SAFETY: a live item; the keys are constants
        let size = details.as_ref().and_then(|i| unsafe { i.GetUInt64(&PKEY_Size) }.ok()).unwrap_or(0);
        // SAFETY: as above
        let modified = details.as_ref().and_then(|i| unsafe { i.GetFileTime(&PKEY_DateModified) }.ok()).and_then(|t| {
            // in steps of 100 ns since 1601
            let ticks = (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
            let since_1601 = Duration::from_nanos(ticks.checked_mul(100)?);
            UNIX_EPOCH.checked_add(since_1601.checked_sub(Duration::from_secs(11_644_473_600))?)
        });
        Entry { key: found.name.to_lowercase(), name: found.name.clone(), dir: found.dir, size: if found.dir { 0 } else { size }, modified, hidden: found.name.starts_with('.'), cloud: 0 }
    }

    /// The names of the devices plugged in.
    pub fn names() -> Vec<String> {
        let _com = Com::new();
        devices().into_iter().map(|d| d.name).collect()
    }

    pub fn list(path: &Path) -> io::Result<Vec<Entry>> {
        let _com = Com::new();
        let found = if path.as_os_str() == ROOT { devices() } else { inside(&find(path)?)? };
        Ok(found
            .iter()
            .map(|item| {
                remember(&path.join(&item.name), &item.item);
                entry(item)
            })
            .collect())
    }

    /// The bytes in the file or folder at `path`.
    pub fn size(path: &Path, progress: &Progress) -> u64 {
        fn walk(item: &Item, progress: &Progress) -> u64 {
            if !item.dir {
                return entry(item).size;
            }
            let mut total = 0;
            for child in inside(&item.item).unwrap_or_default() {
                if progress.stopped() {
                    break;
                }
                total += walk(&child, progress);
            }
            total
        }
        let _com = Com::new();
        let Ok(item) = find(path) else { return 0 };
        // SAFETY: a live item
        let attributes = unsafe { item.GetAttributes(SFGAO_FOLDER | SFGAO_STREAM) }.unwrap_or_default();
        let dir = attributes.0 & SFGAO_FOLDER.0 != 0 && attributes.0 & SFGAO_STREAM.0 == 0;
        walk(&Item { item, name: String::new(), dir }, progress)
    }

    fn stream_to(item: &Item, file: &mut std::fs::File, progress: &Progress) -> io::Result<()> {
        // SAFETY: a live item
        let stream: IStream = unsafe { item.item.BindToHandler(None, &BHID_Stream) }.map_err(io::Error::other)?;
        let mut buffer = vec![0u8; 1 << 20];
        let mut arrived = 0u64;
        loop {
            if progress.stopped() {
                return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
            }
            let mut read = 0u32;
            // SAFETY: the buffer is as long as said
            unsafe { stream.Read(buffer.as_mut_ptr().cast(), buffer.len() as u32, Some(&mut read)) }.ok().map_err(io::Error::other)?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read as usize])?;
            arrived += u64::from(read);
            progress.bytes.fetch_add(u64::from(read), Ordering::Relaxed);
        }
        // a pulled cable can end a file early without an error
        let expected = entry(item).size;
        if arrived < expected {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "the device stopped sending: not copied"));
        }
        Ok(())
    }

    /// Writes one item to `to`, which is ours alone until it is done.
    fn fetch(item: &Item, to: &Path, progress: &Progress) -> io::Result<()> {
        progress.working_on(to);
        let modified = entry(item).modified;
        if item.dir {
            // fails if something is there, so what is removed below is only ever our own
            std::fs::create_dir(to)?;
            return inside(&item.item)
                .and_then(|all| all.iter().try_for_each(|child| fetch(child, &to.join(&child.name), progress)))
                .inspect_err(|_| {
                    let _ = std::fs::remove_dir_all(to);
                });
        }
        let part = crate::copy::part_for(to);
        let done = std::fs::File::create_new(&part).and_then(|mut file| {
            stream_to(item, &mut file, progress)?;
            if let Some(t) = modified.filter(|t| *t < SystemTime::now()) {
                let _ = file.set_modified(t);
            }
            Ok(())
        });
        done.and_then(|()| crate::copy::put(&part, to)).inspect_err(|_| {
            let _ = std::fs::remove_file(&part);
        })?;
        progress.files.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// Copies from a device into the folder `into`, under a name nothing there has.
    pub fn download(path: &Path, into: &Path, progress: &Progress) -> io::Result<PathBuf> {
        let _com = Com::new();
        let name = path.file_name().and_then(|n| n.to_str()).ok_or(io::ErrorKind::NotFound)?;
        let among = match path.parent() {
            Some(parent) if parent.as_os_str() != ROOT => inside(&find(parent)?)?,
            _ => return Err(io::Error::other("open the device and copy what is inside")),
        };
        let item = among.into_iter().find(|i| i.name == name).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no longer on the device"))?;
        let to = crate::ops::claim(into, name, item.dir);
        fetch(&item, &to, progress)?;
        Ok(to.to_path_buf())
    }

    /// Copies a file or folder onto a device. Windows does it, with its own progress window, and
    /// asks before replacing anything.
    pub fn upload(source: &Path, into: &Path) -> io::Result<()> {
        let _com = Com::new();
        let from = if is(source) { find(source)? } else { open(&source.to_string_lossy())? };
        let to = find(into)?;
        // SAFETY: COM calls on live objects
        let aborted = unsafe {
            let operation: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL).map_err(io::Error::other)?;
            operation.CopyItem(&from, &to, PCWSTR::null(), None).map_err(io::Error::other)?;
            operation.PerformOperations().map_err(io::Error::other)?;
            operation.GetAnyOperationsAborted().map_err(io::Error::other)?.as_bool()
        };
        if aborted {
            return Err(io::Error::other("not everything was copied to the device"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_paths_and_names() {
        assert_eq!(is(Path::new(r"mtp:\Phone\DCIM")), cfg!(windows));
        assert_eq!(is(Path::new("mtp:")), cfg!(windows));
        assert!(!is(Path::new("C:/mtp:")) && !is(Path::new("")));
        assert_eq!(safe(r"..\a:b?.txt"), ".._a_b_.txt");
        assert_eq!(safe(".. "), "_");
    }

    /// Needs a phone plugged in, unlocked and set to file transfer: `cargo test phone -- --ignored`.
    /// Only reads from it.
    #[test]
    #[ignore]
    #[cfg(windows)]
    fn a_plugged_in_phone_can_be_read() {
        let root = PathBuf::from(ROOT);
        let device = list(&root).unwrap().into_iter().next().expect("a device");
        let storage = root.join(&device.name).join(&list(&root.join(&device.name)).unwrap().first().expect("storage: unlock the phone").name);
        let entries = list(&storage).unwrap();
        println!("{}: {} items in {}", device.name, entries.len(), storage.file_name().unwrap().to_string_lossy());
        // the smallest file that is not empty, so that little is read
        let file = entries.iter().filter(|e| !e.dir && e.size > 0).min_by_key(|e| e.size).expect("a file");
        let dir = std::env::temp_dir().join(format!("racko-phone-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let progress = Progress::default();
        assert_eq!(size(&storage.join(&file.name), &progress), file.size);
        let first = download(&storage.join(&file.name), &dir, &progress).unwrap();
        let second = download(&storage.join(&file.name), &dir, &progress).unwrap();
        let lengths = (std::fs::metadata(&first).unwrap().len(), std::fs::metadata(&second).unwrap().len());
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(lengths, (file.size, file.size));
        assert_ne!(first, second, "the second copy gets a name of its own");
        println!("copied a file of {} bytes twice", file.size);
    }
}
