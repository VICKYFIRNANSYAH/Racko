// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! What can be taken back with Ctrl+Z, and how. Undo never overwrites: a place that has been
//! taken meanwhile is reported instead.

use std::path::{Path, PathBuf};

pub enum Undo {
    /// (where it was, where it went); also a rename
    Moved(Vec<(PathBuf, PathBuf)>),
    /// what a copy made: it goes to the Recycle Bin
    Copied(Vec<PathBuf>),
    /// a new folder, removed only while still empty
    Created(PathBuf),
    /// the original places of what went to the Recycle Bin, and when
    Trashed(Vec<PathBuf>, std::time::SystemTime),
}

pub fn apply(undo: Undo) -> Vec<String> {
    let mut errors = Vec::new();
    let mut note = |path: &Path, e: String| errors.push(format!("{}: {e}", path.display()));
    match undo {
        Undo::Moved(pairs) => {
            for (from, to) in pairs.into_iter().rev() {
                if let Err(e) = crate::ops::relocate(&to, &from) {
                    let at = if e.kind() == std::io::ErrorKind::AlreadyExists { &from } else { &to };
                    note(at, e.to_string());
                }
            }
        }
        Undo::Copied(made) => {
            for p in made {
                if let Err(e) = trash::delete(&p) {
                    note(&p, e.to_string());
                }
            }
        }
        Undo::Created(dir) => {
            if let Err(e) = std::fs::remove_dir(&dir) {
                note(&dir, e.to_string());
            }
        }
        Undo::Trashed(paths, since) => restore(paths, since, &mut errors),
    }
    errors
}

/// The path through no link and by no short 8.3 name, which is how the bin records it: the folder
/// may have been reached either way.
#[cfg(any(windows, all(unix, not(target_os = "macos"))))]
fn real(path: &Path) -> PathBuf {
    match (path.parent().and_then(|dir| dir.canonicalize().ok()), path.file_name()) {
        (Some(dir), Some(name)) => dir.join(name),
        _ => path.to_path_buf(),
    }
}

#[cfg(any(windows, all(unix, not(target_os = "macos"))))]
fn restore(paths: Vec<PathBuf>, since: std::time::SystemTime, errors: &mut Vec<String>) {
    use trash::os_limited::{list, restore_all};
    // the bin records whole seconds
    let since = since.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) - 2;
    let mut items = match list() {
        Ok(items) => items,
        Err(e) => return errors.push(e.to_string()),
    };
    items.retain(|i| i.time_deleted >= since);
    items.sort_by_key(|i| std::cmp::Reverse(i.time_deleted));
    let wanted: Vec<_> = paths.iter().map(|p| real(p)).filter_map(|p| items.iter().position(|i| real(&i.original_path()) == p).map(|k| items.remove(k))).collect();
    if wanted.len() < paths.len() {
        errors.push("not everything is in the Recycle Bin any more".into());
    }
    if let Err(e) = restore_all(wanted) {
        errors.push(e.to_string());
    }
}

#[cfg(target_os = "macos")]
fn restore(_: Vec<PathBuf>, _: std::time::SystemTime, errors: &mut Vec<String>) {
    errors.push("on macOS, put items back from the Trash in Finder".into());
}

#[cfg(test)]
mod tests {
    use super::*;

    // Windows meets the same with a short 8.3 name, such as the TEMP of the CI machines
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn what_was_deleted_by_way_of_a_link_comes_back() {
        use crate::ops::{run, Job, Progress};
        let d = std::env::temp_dir().join(format!("racko-test-linked-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("real")).unwrap();
        std::os::unix::fs::symlink("real", d.join("link")).unwrap();
        std::fs::write(d.join("link/racko-test-linked.txt"), "1").unwrap();
        let report = run(Job::Trash(vec![d.join("link/racko-test-linked.txt")]), &Progress::default());
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(apply(report.undo.unwrap()), Vec::<String>::new());
        assert_eq!(std::fs::read_to_string(d.join("real/racko-test-linked.txt")).unwrap(), "1");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_move_is_taken_back_but_never_over_something() {
        let d = std::env::temp_dir().join(format!("racko-test-undo-{}", std::process::id()));
        std::fs::create_dir_all(d.join("to")).unwrap();
        std::fs::write(d.join("to/f"), "1").unwrap();
        assert!(apply(Undo::Moved(vec![(d.join("f"), d.join("to/f"))])).is_empty());
        assert!(d.join("f").exists());
        std::fs::write(d.join("to/f"), "2").unwrap();
        assert_eq!(apply(Undo::Moved(vec![(d.join("f"), d.join("to/f"))])).len(), 1);
        assert_eq!(std::fs::read_to_string(d.join("f")).unwrap(), "1");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
