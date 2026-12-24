// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Thumbnails and previews, made on worker threads and kept while they are useful.

use eframe::egui::{self, ColorImage, TextureHandle};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

pub const THUMB: u32 = 128;
const LARGE: u32 = 768;
/// Thumbnails kept; past this the cache starts over.
const KEEP: usize = 800;

pub enum Content {
    Picture(TextureHandle, [u32; 2]),
    Text(String),
    /// folders and files directly inside
    Folder(usize, usize),
    Nothing,
}

enum Made {
    Picture(ColorImage, [u32; 2]),
    Text(String),
    Folder(usize, usize),
    Nothing,
}

type Key = (PathBuf, u32);

pub struct Media {
    ask: Sender<Key>,
    answers: Receiver<(Key, Made)>,
    /// `None` while being made
    cache: HashMap<Key, (Option<SystemTime>, Option<Content>)>,
}

pub fn is_picture(ext: &str) -> bool {
    ["png", "jpg", "jpeg", "gif", "bmp", "webp", "ico", "tif", "tiff"].contains(&ext)
}

impl Media {
    pub fn new(ctx: egui::Context) -> Media {
        let (ask, todo) = channel::<Key>();
        let (done, answers) = channel();
        let todo = Arc::new(Mutex::new(todo));
        for _ in 0..2 {
            let (todo, done, ctx) = (todo.clone(), done.clone(), ctx.clone());
            std::thread::spawn(move || loop {
                let next = todo.lock().map(|t| t.recv());
                let Ok(Ok(key)) = next else { break };
                let made = make(&key.0, key.1);
                if done.send((key, made)).is_err() {
                    break;
                }
                ctx.request_repaint();
            });
        }
        Media { ask, answers, cache: HashMap::new() }
    }

    pub fn receive(&mut self, ctx: &egui::Context) {
        for (key, made) in self.answers.try_iter() {
            let content = match made {
                Made::Picture(img, size) => Content::Picture(ctx.load_texture(key.0.to_string_lossy(), img, Default::default()), size),
                Made::Text(t) => Content::Text(t),
                Made::Folder(d, f) => Content::Folder(d, f),
                Made::Nothing => Content::Nothing,
            };
            if let Some(slot) = self.cache.get_mut(&key) {
                slot.1 = Some(content);
            }
        }
    }

    fn get(&mut self, path: &Path, edge: u32, modified: Option<SystemTime>) -> Option<&Content> {
        let key = (path.to_path_buf(), edge);
        if self.cache.get(&key).is_none_or(|(m, _)| *m != modified) {
            if self.cache.len() >= KEEP {
                self.cache.clear();
            }
            self.cache.insert(key.clone(), (modified, None));
            let _ = self.ask.send(key.clone());
        }
        self.cache.get(&key).and_then(|c| c.1.as_ref())
    }

    pub fn thumbnail(&mut self, path: &Path, modified: Option<SystemTime>) -> Option<&TextureHandle> {
        match self.get(path, THUMB, modified)? {
            Content::Picture(t, _) => Some(t),
            _ => None,
        }
    }

    pub fn preview(&mut self, path: &Path, modified: Option<SystemTime>) -> Option<&Content> {
        self.get(path, LARGE, modified)
    }
}

fn make(path: &Path, edge: u32) -> Made {
    if path.is_dir() {
        let (mut dirs, mut files) = (0, 0);
        for e in std::fs::read_dir(path).into_iter().flatten().flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                dirs += 1;
            } else {
                files += 1;
            }
        }
        return Made::Folder(dirs, files);
    }
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if is_picture(&ext) {
        // a giant picture would take gigabytes of memory to open
        let Ok((w, h)) = image::image_dimensions(path) else { return Made::Nothing };
        if u64::from(w) * u64::from(h) > 80_000_000 {
            return Made::Nothing;
        }
        let Ok(img) = image::open(path) else { return Made::Nothing };
        let small = if w > edge || h > edge { img.thumbnail(edge, edge) } else { img }.to_rgba8();
        let size = [small.width() as usize, small.height() as usize];
        return Made::Picture(ColorImage::from_rgba_unmultiplied(size, small.as_raw()), [w, h]);
    }
    if edge == THUMB {
        return Made::Nothing;
    }
    // text: the first part, if it has no zero bytes
    let mut head = Vec::new();
    let read = std::fs::File::open(path).and_then(|f| f.take(16 * 1024).read_to_end(&mut head));
    if read.is_err() || head.is_empty() || head.contains(&0) {
        return Made::Nothing;
    }
    Made::Text(String::from_utf8_lossy(&head).into_owned())
}
