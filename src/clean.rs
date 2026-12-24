// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Developer cleaner: finds build folders that a build or an install brings back.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Junk {
    pub path: PathBuf,
    pub bytes: u64,
}

fn rebuildable(parent: &Path, name: &str) -> bool {
    match name {
        "node_modules" => parent.join("package.json").is_file(),
        "target" => parent.join("Cargo.toml").is_file(),
        "__pycache__" => true,
        _ => false,
    }
}

fn skipped(name: &str) -> bool {
    name.starts_with('.') || ["AppData", "Program Files", "Program Files (x86)", "ProgramData", "Windows", "Library"].contains(&name)
}

/// Links are never followed.
pub fn scan(root: &Path, cancel: &AtomicBool) -> Vec<Junk> {
    let mut found = Vec::new();
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let Ok(items) = std::fs::read_dir(&dir) else { continue };
        for item in items.flatten() {
            if !item.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let name = item.file_name().to_string_lossy().into_owned();
            if rebuildable(&dir, &name) {
                found.push(Junk { bytes: weigh(&item.path(), cancel), path: item.path() });
            } else if !skipped(&name) {
                todo.push(item.path());
            }
        }
    }
    found.sort_unstable_by(|a, b| b.bytes.cmp(&a.bytes));
    found
}

fn weigh(dir: &Path, cancel: &AtomicBool) -> u64 {
    let mut total = 0;
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        for item in std::fs::read_dir(d).into_iter().flatten().flatten() {
            match item.metadata() {
                Ok(m) if m.is_dir() => todo.push(item.path()),
                Ok(m) if m.is_file() => total += m.len(),
                _ => {}
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_only_what_can_be_built_again() {
        let d = std::env::temp_dir().join(format!("racko-test-clean-{}", std::process::id()));
        for dir in ["app/node_modules/x", "rust/target", "photos/target", "py/__pycache__"] {
            std::fs::create_dir_all(d.join(dir)).unwrap();
        }
        std::fs::write(d.join("app/package.json"), "{}").unwrap();
        std::fs::write(d.join("rust/Cargo.toml"), "").unwrap();
        std::fs::write(d.join("rust/target/bin"), "12345").unwrap();
        let found = scan(&d, &AtomicBool::new(false));
        assert_eq!(found.len(), 3);
        assert_eq!((found[0].path.clone(), found[0].bytes), (d.join("rust").join("target"), 5));
        assert!(!found.iter().any(|j| j.path.starts_with(d.join("photos"))));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
