// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! What takes up space: the sizes of a folder's children, and a map where area is size.

use eframe::egui::{self, pos2, vec2, Rect};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

pub struct Child {
    pub path: PathBuf,
    pub dir: bool,
    pub bytes: u64,
}

pub struct Map {
    pub root: PathBuf,
    pub children: Vec<Child>,
    incoming: Receiver<Child>,
    pub busy: bool,
    cancel: Arc<AtomicBool>,
}

impl Drop for Map {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

/// Bytes of all files under `dir`; links are not followed.
pub fn weigh(dir: &Path, cancel: &AtomicBool) -> u64 {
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

impl Map {
    pub fn start(root: PathBuf, ctx: egui::Context) -> Map {
        let (tx, incoming) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let (stop, dir) = (cancel.clone(), root.clone());
        std::thread::spawn(move || {
            for item in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(meta) = item.metadata() else { continue };
                if meta.file_type().is_symlink() {
                    continue;
                }
                let bytes = if meta.is_dir() { weigh(&item.path(), &stop) } else { meta.len() };
                if tx.send(Child { path: item.path(), dir: meta.is_dir(), bytes }).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
            drop(tx);
            ctx.request_repaint();
        });
        Map { root, children: Vec::new(), incoming, busy: true, cancel }
    }

    pub fn receive(&mut self) {
        let before = self.children.len();
        loop {
            match self.incoming.try_recv() {
                Ok(c) => self.children.push(c),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.busy = false;
                    break;
                }
                Err(_) => break,
            }
        }
        if self.children.len() != before {
            self.children.sort_unstable_by(|a, b| b.bytes.cmp(&a.bytes));
        }
    }
}

/// Splits `area` among `sizes` (largest first) in proportion: each half of the list takes its
/// share of the longer side.
pub fn layout(sizes: &[u64], area: Rect) -> Vec<Rect> {
    let mut out = vec![Rect::from_min_size(area.min, vec2(0.0, 0.0)); sizes.len()];
    split(sizes, area, &mut out);
    out
}

fn split(sizes: &[u64], area: Rect, out: &mut [Rect]) {
    let total: u64 = sizes.iter().sum();
    if sizes.len() <= 1 || total == 0 {
        if let (Some(first), true) = (out.first_mut(), total > 0) {
            *first = area;
        }
        return;
    }
    let mut half = 0;
    let mut k = 0;
    while k < sizes.len() - 1 && (k == 0 || half + sizes[k] <= total / 2) {
        half += sizes[k];
        k += 1;
    }
    let share = (half as f64 / total as f64) as f32;
    let (a, b) = if area.width() >= area.height() {
        let x = area.left() + area.width() * share;
        (Rect::from_min_max(area.min, pos2(x, area.bottom())), Rect::from_min_max(pos2(x, area.top()), area.max))
    } else {
        let y = area.top() + area.height() * share;
        (Rect::from_min_max(area.min, pos2(area.right(), y)), Rect::from_min_max(pos2(area.left(), y), area.max))
    };
    split(&sizes[..k], a, &mut out[..k]);
    split(&sizes[k..], b, &mut out[k..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_follow_sizes() {
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 50.0));
        let r = layout(&[50, 30, 20], area);
        for (rect, share) in r.iter().zip([0.5, 0.3, 0.2]) {
            assert!((rect.area() / area.area() - share).abs() < 0.001, "{rect:?}");
        }
    }
}
