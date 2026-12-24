// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Searching under a folder, or every drive: results arrive while the walk goes on.

use crate::fs::{matches, Entry};
use eframe::egui;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The walk stops here: more rows than this help nobody.
pub const LIMIT: usize = 10_000;

pub struct Search {
    pub found: Receiver<Vec<Entry>>,
    cancel: Arc<AtomicBool>,
}

impl Drop for Search {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// Entries found carry their full path as the name, so everything that works on a folder's
/// entries works on results too (joining a full path to a folder gives the full path).
pub fn start(roots: Vec<PathBuf>, needle: String, ctx: egui::Context) -> Search {
    let (tx, found) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    std::thread::spawn(move || {
        let needle = needle.to_lowercase();
        let mut todo = roots;
        let (mut batch, mut total, mut sent) = (Vec::new(), 0, Instant::now());
        // breadth first: what is near the top appears first
        let mut at = 0;
        while at < todo.len() && total < LIMIT && !stop.load(Ordering::Relaxed) {
            let dir = std::mem::take(&mut todo[at]);
            at += 1;
            for item in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let Ok(kind) = item.file_type() else { continue };
                if kind.is_dir() {
                    todo.push(item.path());
                }
                let key = item.file_name().to_string_lossy().to_lowercase();
                if !matches(&key, &needle) {
                    continue;
                }
                let meta = item.metadata().ok();
                batch.push(Entry {
                    name: item.path().to_string_lossy().into_owned(),
                    key,
                    dir: kind.is_dir(),
                    size: meta.as_ref().map_or(0, |m| m.len()),
                    modified: meta.and_then(|m| m.modified().ok()),
                    hidden: false,
                    cloud: 0,
                });
                total += 1;
            }
            if !batch.is_empty() && sent.elapsed() > Duration::from_millis(200) {
                if tx.send(std::mem::take(&mut batch)).is_err() {
                    return;
                }
                ctx.request_repaint();
                sent = Instant::now();
            }
        }
        let _ = tx.send(batch);
        ctx.request_repaint();
    });
    Search { found, cancel }
}
