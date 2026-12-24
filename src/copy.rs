// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Copying one file so that it keeps its date, and so that a big one shows how far it is and can
//! be paused or cancelled half way. A file that is already there is never written over.
//!
//! What is being written has a name of its own until it is whole. A half copy never carries the
//! real name, not even when the program is killed or the power goes.

use crate::ops::Progress;
#[cfg(not(windows))]
use std::fs::File;
use std::fs::{FileTimes, Metadata};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// A name of our own next to `dst`, for what is still being written.
pub fn part_for(dst: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let name = format!(".racko-part-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let part = dst.with_file_name(name);
        if std::fs::symlink_metadata(&part).is_err() {
            return part;
        }
    }
}

/// Gives the finished `part` its real name, unless something has taken that name meanwhile.
#[cfg(windows)]
pub fn put(part: &Path, dst: &Path) -> io::Result<()> {
    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
    }
    let (from, to) = (wide(part)?, wide(dst)?);
    // SAFETY: both names end in zero. No flags: an existing file is not replaced
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) } != 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(not(windows))]
pub fn put(part: &Path, dst: &Path) -> io::Result<()> {
    if std::fs::symlink_metadata(dst).is_ok() {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "already exists"));
    }
    std::fs::rename(part, dst)
}

/// Copies the file `src` to `dst`, which must not exist.
pub fn file(src: &Path, dst: &Path, progress: &Progress) -> io::Result<()> {
    if std::fs::symlink_metadata(dst).is_ok() {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "already exists"));
    }
    progress.working_on(src);
    let part = part_for(dst);
    contents(src, &part, progress).and_then(|()| put(&part, dst)).inspect_err(|_| {
        let _ = std::fs::remove_file(&part);
    })
}

/// Linux and the other Unixes: piece by piece. `io::copy` still lets the kernel do the work.
#[cfg(all(unix, not(target_os = "macos")))]
fn contents(src: &Path, dst: &Path, progress: &Progress) -> io::Result<()> {
    use std::io::Read;
    /// how much is copied between two looks at pause and cancel
    const PIECE: u64 = 4 * 1024 * 1024;

    let meta = std::fs::metadata(src)?;
    // a pipe or a device would be read forever
    if !meta.is_file() {
        return Err(io::Error::other(format!("not a regular file: {}", src.display())));
    }
    let mut from = File::open(src)?;
    let mut to = File::create_new(dst)?;
    loop {
        if progress.stopped() {
            return Err(io::Error::other("cancelled"));
        }
        let n = io::copy(&mut (&mut from).take(PIECE), &mut to)?;
        if n == 0 {
            break;
        }
        progress.bytes.fetch_add(n, Ordering::Relaxed);
    }
    // not every file system takes these; the contents are there either way
    let _ = to.set_times(times(&meta));
    // last, as it may make the file read only
    let _ = to.set_permissions(meta.permissions());
    Ok(())
}

/// macOS: a clone where the drive can make one, done at once and taking no more room. Otherwise
/// the system's copy, which keeps dates, tags and other attributes, and calls back as it goes.
#[cfg(target_os = "macos")]
fn contents(src: &Path, dst: &Path, progress: &Progress) -> io::Result<()> {
    use std::ffi::{c_char, c_int, c_void, CString};
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    // from copyfile.h
    const ALL: u32 = 0b1111; // access list, mode and dates, extended attributes, contents
    const STATUS_CB: u32 = 6;
    const STATUS_CTX: u32 = 7;
    const COPIED: u32 = 8;
    const COPY_DATA: c_int = 4;
    const IN_PROGRESS: c_int = 4;
    const CONTINUE: c_int = 0;
    const QUIT: c_int = 2;

    type Status = unsafe extern "C" fn(c_int, c_int, *mut c_void, *const c_char, *const c_char, *mut c_void) -> c_int;
    extern "C" {
        fn clonefile(from: *const c_char, to: *const c_char, flags: u32) -> c_int;
        fn copyfile_state_alloc() -> *mut c_void;
        fn copyfile_state_free(state: *mut c_void) -> c_int;
        fn copyfile_state_set(state: *mut c_void, flag: u32, value: *const c_void) -> c_int;
        fn copyfile_state_get(state: *mut c_void, flag: u32, value: *mut c_void) -> c_int;
        fn fcopyfile(from: c_int, to: c_int, state: *mut c_void, flags: u32) -> c_int;
    }

    struct Watch<'a> {
        progress: &'a Progress,
        counted: u64,
    }

    unsafe extern "C" fn step(what: c_int, stage: c_int, state: *mut c_void, _: *const c_char, _: *const c_char, data: *mut c_void) -> c_int {
        if (what, stage) != (COPY_DATA, IN_PROGRESS) {
            return CONTINUE;
        }
        // SAFETY: `data` is the `Watch` below, which outlives the call that runs this
        let watch = unsafe { &mut *data.cast::<Watch>() };
        let mut copied: i64 = 0;
        // SAFETY: `state` is the running copy's, and this value is an `off_t`
        if unsafe { copyfile_state_get(state, COPIED, (&mut copied as *mut i64).cast()) } == 0 {
            let copied = copied.max(0) as u64;
            watch.progress.bytes.fetch_add(copied.saturating_sub(watch.counted), Ordering::Relaxed);
            watch.counted = copied;
        }
        // waits here while paused
        if watch.progress.stopped() {
            QUIT
        } else {
            CONTINUE
        }
    }

    let meta = std::fs::metadata(src)?;
    // a pipe or a device would be read forever
    if !meta.is_file() {
        return Err(io::Error::other(format!("not a regular file: {}", src.display())));
    }
    // the tests copy within one drive, where a clone is over before it can be paused
    if !cfg!(test) {
        let (from, to) = (CString::new(src.as_os_str().as_bytes())?, CString::new(dst.as_os_str().as_bytes())?);
        // SAFETY: both names end in zero. It fails on another drive and where clones are unknown
        if unsafe { clonefile(from.as_ptr(), to.as_ptr(), 0) } == 0 {
            progress.bytes.fetch_add(meta.len(), Ordering::Relaxed);
            return Ok(());
        }
    }
    let from = File::open(src)?;
    let to = std::fs::OpenOptions::new().write(true).create_new(true).mode(meta.permissions().mode()).open(dst)?;
    let mut watch = Watch { progress, counted: 0 };
    let callback: Status = step;
    // SAFETY: the files stay open and `watch` lives until the state is freed
    let (done, error) = unsafe {
        let state = copyfile_state_alloc();
        if state.is_null() {
            return Err(io::Error::last_os_error());
        }
        copyfile_state_set(state, STATUS_CB, callback as *const c_void);
        copyfile_state_set(state, STATUS_CTX, (&mut watch as *mut Watch).cast());
        let done = fcopyfile(from.as_raw_fd(), to.as_raw_fd(), state, ALL);
        let error = io::Error::last_os_error();
        copyfile_state_free(state);
        (done, error)
    };
    if done < 0 {
        return Err(if progress.cancel.load(Ordering::Relaxed) { io::Error::other("cancelled") } else { error });
    }
    // what the callback did not count
    progress.bytes.fetch_add(meta.len().saturating_sub(watch.counted), Ordering::Relaxed);
    Ok(())
}

/// Windows: the system's copy keeps dates and attributes, and calls back as it goes.
#[cfg(windows)]
fn contents(src: &Path, dst: &Path, progress: &Progress) -> io::Result<()> {
    use std::ffi::c_void;

    type Routine = unsafe extern "system" fn(i64, i64, i64, i64, u32, u32, *mut c_void, *mut c_void, *mut c_void) -> u32;
    #[link(name = "kernel32")]
    extern "system" {
        fn CopyFileExW(from: *const u16, to: *const u16, routine: Option<Routine>, data: *mut c_void, cancel: *mut i32, flags: u32) -> i32;
    }
    const FAIL_IF_EXISTS: u32 = 1;
    const CONTINUE: u32 = 0;
    const CANCEL: u32 = 1;

    struct Watch<'a> {
        progress: &'a Progress,
        counted: u64,
    }

    unsafe extern "system" fn step(_: i64, copied: i64, _: i64, _: i64, _: u32, _: u32, _: *mut c_void, _: *mut c_void, data: *mut c_void) -> u32 {
        // SAFETY: `data` is the `Watch` below, which outlives the call that runs this
        let watch = unsafe { &mut *data.cast::<Watch>() };
        let copied = copied.max(0) as u64;
        watch.progress.bytes.fetch_add(copied.saturating_sub(watch.counted), Ordering::Relaxed);
        watch.counted = copied;
        // waits here while paused
        if watch.progress.stopped() {
            CANCEL
        } else {
            CONTINUE
        }
    }

    let (from, to) = (wide(src)?, wide(dst)?);
    let mut watch = Watch { progress, counted: 0 };
    // SAFETY: both names end in zero, and `watch` lives until the call returns
    let done = unsafe { CopyFileExW(from.as_ptr(), to.as_ptr(), Some(step), (&mut watch as *mut Watch).cast(), std::ptr::null_mut(), FAIL_IF_EXISTS) };
    if done != 0 {
        Ok(())
    } else if progress.cancel.load(Ordering::Relaxed) {
        Err(io::Error::other("cancelled"))
    } else {
        Err(io::Error::last_os_error())
    }
}

/// The name as Windows takes it, with the prefix that allows more than 260 characters.
#[cfg(windows)]
fn wide(path: &Path) -> io::Result<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;
    let full = std::path::absolute(path)?;
    let mut name: Vec<u16> = full.as_os_str().encode_wide().collect();
    let slash = u16::from(b'\\');
    if name.len() >= 248 && !name.starts_with(&[slash, slash, u16::from(b'?'), slash]) {
        let (skip, prefix) = if name.starts_with(&[slash, slash]) { (2, r"\\?\UNC\") } else { (0, r"\\?\") };
        name.splice(..skip, prefix.encode_utf16());
    }
    name.push(0);
    Ok(name)
}

fn times(meta: &Metadata) -> FileTimes {
    let mut times = FileTimes::new();
    if let Ok(t) = meta.modified() {
        times = times.set_modified(t);
    }
    if let Ok(t) = meta.accessed() {
        times = times.set_accessed(t);
    }
    times
}

/// Gives a copied folder the date of the original. Only after its contents are in: each of them
/// changes the date again.
pub fn folder_times(original: &Metadata, folder: &Path) {
    #[cfg(windows)]
    let open = {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_WRITE_ATTRIBUTES, and FILE_FLAG_BACKUP_SEMANTICS which opening a folder needs
        std::fs::OpenOptions::new().access_mode(0x100).custom_flags(0x0200_0000).open(folder)
    };
    #[cfg(not(windows))]
    let open = File::open(folder);
    // a date that cannot be set is no reason to call the copy failed
    let _ = open.and_then(|f| f.set_times(times(original)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("racko-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_copy_keeps_the_dates() {
        let d = scratch("dates");
        std::fs::create_dir_all(d.join("a/sub")).unwrap();
        std::fs::write(d.join("a/sub/f"), "1").unwrap();
        std::fs::write(d.join("a/locked"), "2").unwrap();
        let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_500_000_000);
        for name in ["a/sub/f", "a/locked"] {
            File::options().write(true).open(d.join(name)).unwrap().set_modified(old).unwrap();
        }
        let mut read_only = std::fs::metadata(d.join("a/locked")).unwrap().permissions();
        read_only.set_readonly(true);
        std::fs::set_permissions(d.join("a/locked"), read_only).unwrap();
        for folder in ["a/sub", "a"] {
            let mut stamp = std::fs::metadata(d.join("a/sub/f")).unwrap();
            stamp = std::fs::metadata(d.join("a/locked")).unwrap_or(stamp);
            folder_times(&stamp, &d.join(folder));
        }

        let job = crate::ops::Job::Copy(vec![d.join("a")], d.join("out"));
        std::fs::create_dir(d.join("out")).unwrap();
        let report = crate::ops::run(job, &Progress::default());
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        for name in ["a", "a/sub", "a/sub/f", "a/locked"] {
            let date = std::fs::metadata(d.join("out").join(name)).unwrap().modified().unwrap();
            assert_eq!(date, old, "{name}");
        }
        assert!(std::fs::metadata(d.join("out/a/locked")).unwrap().permissions().readonly());
        for name in ["a/locked", "out/a/locked"] {
            let mut writable = std::fs::metadata(d.join(name)).unwrap().permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            writable.set_readonly(false);
            std::fs::set_permissions(d.join(name), writable).unwrap();
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_file_in_the_way_is_left_alone() {
        let d = scratch("in-the-way");
        std::fs::write(d.join("new"), "new").unwrap();
        std::fs::write(d.join("old"), "old").unwrap();
        assert!(file(&d.join("new"), &d.join("old"), &Progress::default()).is_err());
        assert_eq!(std::fs::read_to_string(d.join("old")).unwrap(), "old");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_copy_keeps_the_attributes() {
        let d = scratch("attributes");
        std::fs::write(d.join("old"), "1").unwrap();
        let xattr = |args: &[&str]| std::process::Command::new("xattr").args(args).current_dir(&d).output().unwrap();
        assert!(xattr(&["-w", "user.racko", "kept", "old"]).status.success());
        file(&d.join("old"), &d.join("new"), &Progress::default()).unwrap();
        assert_eq!(xattr(&["-p", "user.racko", "new"]).stdout, b"kept\n");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_big_file_can_be_cancelled_half_way() {
        let d = scratch("cancel");
        const SIZE: u64 = 256 * 1024 * 1024;
        File::create(d.join("big")).unwrap().set_len(SIZE).unwrap();
        std::fs::create_dir(d.join("out")).unwrap();
        let progress = std::sync::Arc::new(Progress::default());
        let watched = progress.clone();
        let canceller = std::thread::spawn(move || {
            while watched.bytes.load(Ordering::Relaxed) == 0 {
                std::thread::yield_now();
            }
            watched.cancel.store(true, Ordering::Relaxed);
        });
        let report = crate::ops::run(crate::ops::Job::Copy(vec![d.join("big")], d.join("out")), &progress);
        canceller.join().unwrap();
        assert_eq!(report.errors.len(), 1, "{:?}", report.errors);
        assert!(progress.bytes.load(Ordering::Relaxed) < SIZE);
        // the half copy is gone, the original is whole
        assert!(!d.join("out/big").exists());
        assert_eq!(std::fs::metadata(d.join("big")).unwrap().len(), SIZE);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
