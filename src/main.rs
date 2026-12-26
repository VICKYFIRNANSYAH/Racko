// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Racko: everything in its rack.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod archive;
mod clean;
mod config;
mod copy;
mod device;
mod extras;
mod fs;
mod history;
mod i18n;
mod icons;
mod media;
mod ops;
mod search;
mod theme;
mod treemap;
mod ui;
mod watch;
#[cfg(windows)]
mod win;

use eframe::egui;
use std::path::PathBuf;

/// Command line: an optional folder, and for pictures of the window
/// `--screenshot out.png [--settings] [--tools] [--split] [--lang xx] [--theme n]` (settings are not saved).
#[derive(Default)]
pub struct Args {
    pub folder: Option<PathBuf>,
    pub screenshot: Option<PathBuf>,
    pub settings: bool,
    pub tools: bool,
    pub lang: Option<i18n::Lang>,
    pub theme: Option<usize>,
    pub split: bool,
}

fn parse(mut list: impl Iterator<Item = String>) -> Args {
    let mut a = Args::default();
    while let Some(x) = list.next() {
        match x.as_str() {
            "--screenshot" => a.screenshot = list.next().map(PathBuf::from),
            "--settings" => a.settings = true,
            "--tools" => a.tools = true,
            "--split" => a.split = true,
            "--lang" => a.lang = list.next().and_then(|c| i18n::Lang::from_code(&c)),
            "--theme" => a.theme = list.next().and_then(|n| n.parse().ok()),
            _ => a.folder = Some(PathBuf::from(x)),
        }
    }
    a
}

fn main() -> eframe::Result {
    let args = parse(std::env::args().skip(1));
    let icon = egui::IconData { rgba: icons::logo_rgba(64), width: 64, height: 64 };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Racko")
            .with_app_id("racko")
            .with_icon(icon)
            .with_inner_size([1180.0, 720.0])
            .with_min_inner_size([640.0, 420.0])
            .with_decorations(false)
            .with_transparent(true),
        centered: true,
        ..Default::default()
    };
    eframe::run_native("Racko", options, Box::new(|cc| Ok(Box::new(app::App::new(cc, args)))))
}
