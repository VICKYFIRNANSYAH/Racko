// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Notices changes other programs make in the folder on screen.

use eframe::egui;
use notify::{RecommendedWatcher, RecursiveMode, Watcher as _};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// Changes arriving within this time are answered with one reload.
const SETTLE: Duration = Duration::from_millis(400);

pub struct Watcher {
    inner: Option<RecommendedWatcher>,
    events: Receiver<()>,
    watched: Vec<PathBuf>,
    since: Option<Instant>,
}

impl Watcher {
    pub fn new(ctx: egui::Context) -> Watcher {
        let (tx, events) = channel();
        let inner = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            // reading a file is not a change
            if event.is_ok_and(|e| !e.kind.is_access()) {
                let _ = tx.send(());
                ctx.request_repaint_after(SETTLE);
            }
        })
        .ok();
        Watcher { inner, events, watched: Vec::new(), since: None }
    }

    /// Watches exactly these folders (not what is under them).
    pub fn follow(&mut self, folders: &[&Path]) {
        if self.watched.len() == folders.len() && self.watched.iter().zip(folders).all(|(a, b)| a == b) {
            return;
        }
        let Some(w) = &mut self.inner else { return };
        for old in self.watched.drain(..) {
            let _ = w.unwatch(&old);
        }
        for dir in folders {
            let _ = w.watch(dir, RecursiveMode::NonRecursive);
            self.watched.push(dir.to_path_buf());
        }
    }

    /// True once after something changed and settled.
    pub fn changed(&mut self) -> bool {
        if self.events.try_iter().count() > 0 {
            self.since.get_or_insert_with(Instant::now);
        }
        let due = self.since.is_some_and(|t| t.elapsed() >= SETTLE);
        if due {
            self.since = None;
        }
        due
    }
}
