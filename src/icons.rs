// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Icons drawn with lines, so they look the same on every system, and the "rack R" logo.

use eframe::egui::{pos2, vec2, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Back,
    Forward,
    Up,
    Refresh,
    Plus,
    Close,
    Minimize,
    Maximize,
    NewFolder,
    Settings,
    Home,
    Screen,
    Download,
    Drive,
    Picture,
    Music,
    Video,
    Folder,
    File,
    List,
    Grid,
    Preview,
    Wrench,
    Split,
    Star,
    Bin,
    Cloud,
    Pin,
    Chevron,
    ChevronDown,
}

/// A page with a coloured band that tells the kind of file.
pub fn file(p: &Painter, r: Rect, ext: &str, line: Color32) {
    paint(p, Icon::File, r, line);
    let color = match ext {
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "svg" | "ico" | "tif" | "tiff" => 0x2f9e6e,
        "mp4" | "mkv" | "mov" | "avi" | "webm" => 0x8e5bd0,
        "mp3" | "wav" | "flac" | "ogg" | "m4a" => 0xd4508c,
        "zip" | "7z" | "rar" | "gz" | "tar" => 0xb8862b,
        "pdf" => 0xd64541,
        "doc" | "docx" | "odt" | "rtf" | "txt" | "md" => 0x2f6fd0,
        "xls" | "xlsx" | "ods" | "csv" => 0x1f8a4c,
        "ppt" | "pptx" | "odp" => 0xd8662a,
        "exe" | "msi" | "bat" | "cmd" | "sh" | "app" | "appimage" => 0x57606f,
        "rs" | "js" | "ts" | "py" | "c" | "cpp" | "h" | "java" | "go" | "html" | "css" | "json" | "toml" | "yml" | "yaml" | "xml" | "php" => 0x0f8a9d,
        _ => return,
    };
    let u = r.width() / 16.0;
    let band = Rect::from_min_max(r.min + vec2(1.5 * u, 8.0 * u), r.min + vec2(11.5 * u, 13.0 * u));
    p.rect_filled(band, CornerRadius::same(u as u8), Color32::from_rgb((color >> 16) as u8, (color >> 8) as u8, color as u8));
}

const COPPER: Color32 = Color32::from_rgb(0xa4, 0x47, 0x1f);
const FOLDER: Color32 = Color32::from_rgb(0xf2, 0xb8, 0x3c);
const FOLDER_BACK: Color32 = Color32::from_rgb(0xd9, 0x9a, 0x22);

/// The logo as strokes on a 0..1 square: the upright, the shelf-shaped bowl and the leg.
const LOGO: [[[f32; 2]; 2]; 5] = [
    [[0.31, 0.22], [0.31, 0.79]],
    [[0.31, 0.24], [0.69, 0.24]],
    [[0.69, 0.24], [0.69, 0.50]],
    [[0.31, 0.50], [0.69, 0.50]],
    [[0.48, 0.52], [0.71, 0.78]],
];

pub fn logo(p: &Painter, r: Rect) {
    let at = |v: [f32; 2]| r.min + vec2(v[0] * r.width(), v[1] * r.height());
    p.rect_filled(r, CornerRadius::same((r.width() * 0.22) as u8), COPPER);
    let width = r.width() * 0.11;
    for [a, b] in LOGO {
        p.line_segment([at(a), at(b)], Stroke::new(width, Color32::WHITE));
        p.circle_filled(at(a), width / 2.0, Color32::WHITE);
        p.circle_filled(at(b), width / 2.0, Color32::WHITE);
    }
}

/// The same logo as pixels, for the window and taskbar icon.
pub fn logo_rgba(size: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    let s = size as f32;
    for y in 0..size {
        for x in 0..size {
            let (px, py) = ((x as f32 + 0.5) / s, (y as f32 + 0.5) / s);
            // distance to the rounded square, then to the nearest stroke
            let (dx, dy) = (((px - 0.5).abs() - 0.28).max(0.0), ((py - 0.5).abs() - 0.28).max(0.0));
            let inside = (0.5 - ((dx * dx + dy * dy).sqrt() - 0.22) * s).clamp(0.0, 1.0);
            let nearest = LOGO
                .iter()
                .map(|[a, b]| {
                    let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
                    let t = (((px - a[0]) * vx + (py - a[1]) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
                    ((px - a[0] - t * vx).powi(2) + (py - a[1] - t * vy).powi(2)).sqrt()
                })
                .fold(f32::MAX, f32::min);
            let white = (0.5 - (nearest - 0.055) * s).clamp(0.0, 1.0);
            for c in [COPPER.r(), COPPER.g(), COPPER.b()] {
                out.push((c as f32 + (255.0 - c as f32) * white) as u8);
            }
            out.push((inside * 255.0) as u8);
        }
    }
    out
}

/// Draws `icon` in a square. Folders and files have colours of their own.
pub fn paint(p: &Painter, icon: Icon, r: Rect, color: Color32) {
    let u = r.width() / 16.0;
    let at = |x: f32, y: f32| pos2(r.min.x + x * u, r.min.y + y * u);
    let stroke = Stroke::new((1.3 * u).max(1.0), color);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect::<Vec<Pos2>>(), stroke));
    };
    let frame = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_stroke(Rect::from_min_max(at(x0, y0), at(x1, y1)), CornerRadius::same((1.5 * u) as u8), stroke, StrokeKind::Middle);
    };
    let block = |x0: f32, y0: f32, x1: f32, y1: f32, c: Color32| {
        p.rect_filled(Rect::from_min_max(at(x0, y0), at(x1, y1)), CornerRadius::same((1.5 * u) as u8), c);
    };
    match icon {
        Icon::Back => {
            line(&[(13.0, 8.0), (3.0, 8.0)]);
            line(&[(7.0, 4.0), (3.0, 8.0), (7.0, 12.0)]);
        }
        Icon::Forward => {
            line(&[(3.0, 8.0), (13.0, 8.0)]);
            line(&[(9.0, 4.0), (13.0, 8.0), (9.0, 12.0)]);
        }
        Icon::Up => {
            line(&[(8.0, 13.0), (8.0, 3.0)]);
            line(&[(4.0, 7.0), (8.0, 3.0), (12.0, 7.0)]);
        }
        Icon::Refresh => {
            let arc: Vec<(f32, f32)> = (0..=20).map(|i| {
                let a = 0.6 + i as f32 * 0.25;
                (8.0 + 5.0 * a.cos(), 8.0 + 5.0 * a.sin())
            }).collect();
            line(&arc);
            line(&[(13.5, 6.0), (12.5, 9.0), (10.0, 7.5)]);
        }
        Icon::Plus => {
            line(&[(8.0, 3.0), (8.0, 13.0)]);
            line(&[(3.0, 8.0), (13.0, 8.0)]);
        }
        Icon::Close => {
            line(&[(4.0, 4.0), (12.0, 12.0)]);
            line(&[(12.0, 4.0), (4.0, 12.0)]);
        }
        Icon::Minimize => line(&[(3.0, 8.0), (13.0, 8.0)]),
        Icon::Maximize => frame(3.5, 3.5, 12.5, 12.5),
        Icon::NewFolder => {
            line(&[(8.0, 13.0), (2.0, 13.0), (2.0, 3.0), (6.0, 3.0), (7.5, 5.0), (14.0, 5.0), (14.0, 8.0)]);
            line(&[(11.5, 9.0), (11.5, 15.0)]);
            line(&[(8.5, 12.0), (14.5, 12.0)]);
        }
        Icon::List => {
            for y in [4.0, 8.0, 12.0] {
                p.circle_filled(at(3.0, y), 1.0 * u, color);
                line(&[(6.0, y), (14.0, y)]);
            }
        }
        Icon::Split => {
            frame(2.0, 3.0, 14.0, 13.0);
            line(&[(8.0, 3.0), (8.0, 13.0)]);
        }
        Icon::Star => line(&[(8.0, 2.0), (9.8, 6.0), (14.0, 6.4), (10.8, 9.2), (11.8, 13.5), (8.0, 11.2), (4.2, 13.5), (5.2, 9.2), (2.0, 6.4), (6.2, 6.0), (8.0, 2.0)]),
        Icon::Bin => {
            line(&[(3.0, 4.5), (13.0, 4.5)]);
            line(&[(6.0, 4.5), (6.5, 2.5), (9.5, 2.5), (10.0, 4.5)]);
            line(&[(4.0, 4.5), (5.0, 14.0), (11.0, 14.0), (12.0, 4.5)]);
        }
        Icon::Cloud => line(&[(4.0, 12.0), (2.5, 10.5), (3.0, 8.5), (5.0, 8.0), (6.0, 5.5), (8.5, 4.5), (11.0, 6.0), (11.5, 8.0), (13.5, 9.0), (13.5, 11.0), (12.0, 12.0), (4.0, 12.0)]),
        Icon::Pin => {
            line(&[(5.5, 2.5), (10.5, 2.5), (10.0, 7.5), (12.0, 9.5), (4.0, 9.5), (6.0, 7.5), (5.5, 2.5)]);
            line(&[(8.0, 9.5), (8.0, 14.0)]);
        }
        Icon::Chevron => line(&[(6.0, 4.0), (10.0, 8.0), (6.0, 12.0)]),
        Icon::ChevronDown => line(&[(4.0, 6.0), (8.0, 10.0), (12.0, 6.0)]),
        Icon::Preview => {
            frame(2.0, 3.0, 14.0, 13.0);
            line(&[(9.5, 3.0), (9.5, 13.0)]);
        }
        Icon::Wrench => {
            p.circle_stroke(at(5.5, 5.5), 3.3 * u, stroke);
            line(&[(8.0, 8.0), (13.5, 13.5)]);
            line(&[(3.0, 3.0), (5.5, 5.5)]);
        }
        Icon::Grid => {
            for (x, y) in [(2.5, 2.5), (9.0, 2.5), (2.5, 9.0), (9.0, 9.0)] {
                frame(x, y, x + 4.5, y + 4.5);
            }
        }
        Icon::Settings => {
            p.circle_stroke(at(8.0, 8.0), 2.3 * u, stroke);
            p.circle_stroke(at(8.0, 8.0), 4.8 * u, stroke);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                line(&[(8.0 + 4.8 * a.cos(), 8.0 + 4.8 * a.sin()), (8.0 + 6.8 * a.cos(), 8.0 + 6.8 * a.sin())]);
            }
        }
        Icon::Home => {
            line(&[(2.0, 8.0), (8.0, 2.5), (14.0, 8.0)]);
            line(&[(4.0, 7.0), (4.0, 13.5), (12.0, 13.5), (12.0, 7.0)]);
        }
        Icon::Screen => {
            frame(2.0, 3.0, 14.0, 11.0);
            line(&[(5.0, 14.0), (11.0, 14.0)]);
        }
        Icon::Download => {
            line(&[(8.0, 2.0), (8.0, 10.0)]);
            line(&[(4.5, 7.0), (8.0, 10.5), (11.5, 7.0)]);
            line(&[(2.5, 13.5), (13.5, 13.5)]);
        }
        Icon::Drive => {
            frame(2.0, 4.5, 14.0, 11.5);
            p.circle_filled(at(11.5, 8.0), 1.0 * u, color);
        }
        Icon::Picture => {
            frame(2.0, 3.0, 14.0, 13.0);
            line(&[(3.0, 12.0), (6.5, 8.0), (9.0, 10.5), (11.0, 9.0), (13.0, 11.0)]);
        }
        Icon::Music => {
            p.circle_filled(at(5.0, 12.0), 2.2 * u, color);
            line(&[(7.0, 12.0), (7.0, 3.0), (12.5, 4.5)]);
        }
        Icon::Video => {
            frame(2.0, 4.0, 10.5, 12.0);
            line(&[(10.5, 7.0), (14.0, 5.0), (14.0, 11.0), (10.5, 9.0)]);
        }
        Icon::Folder => {
            block(1.0, 2.5, 8.0, 7.0, FOLDER_BACK);
            block(1.0, 4.5, 15.0, 13.5, FOLDER);
        }
        Icon::File => {
            line(&[(3.5, 1.5), (10.0, 1.5), (13.0, 4.5), (13.0, 14.5), (3.5, 14.5), (3.5, 1.5)]);
            line(&[(10.0, 1.5), (10.0, 4.5), (13.0, 4.5)]);
        }
    }
}
