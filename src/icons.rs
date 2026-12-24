// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Icons drawn with lines, so they look the same on every system, and the "rack R" logo.

use eframe::egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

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
    Search,
}

/// What a file is, as far as its extension tells: it decides the symbol and the colour.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Picture,
    Video,
    Audio,
    Archive,
    Pdf,
    Document,
    Text,
    Sheet,
    Slides,
    Code,
    Script,
    Program,
    Disc,
    Font,
    Other,
}

impl Kind {
    fn of(ext: &str) -> Kind {
        match ext {
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "svg" | "ico" | "tif" | "tiff" | "heic" | "avif" | "raw" | "psd" => Kind::Picture,
            "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "flv" | "m4v" | "mpg" | "mpeg" | "3gp" => Kind::Video,
            "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "wma" | "opus" | "mid" => Kind::Audio,
            "zip" | "7z" | "rar" | "gz" | "tar" | "bz2" | "xz" | "zst" | "tgz" | "cab" => Kind::Archive,
            "pdf" => Kind::Pdf,
            "doc" | "docx" | "odt" | "rtf" | "pages" | "epub" => Kind::Document,
            "txt" | "md" | "log" | "ini" | "cfg" | "conf" => Kind::Text,
            "xls" | "xlsx" | "xlsm" | "ods" | "csv" | "tsv" | "numbers" => Kind::Sheet,
            "ppt" | "pptx" | "odp" | "key" => Kind::Slides,
            "rs" | "js" | "ts" | "jsx" | "tsx" | "py" | "c" | "cpp" | "h" | "hpp" | "cs" | "java" | "kt" | "go" | "rb" | "swift" | "dart" | "lua" | "sql" | "html" | "htm" | "css" | "json" | "toml" | "yml" | "yaml" | "xml" | "php" | "vue" => Kind::Code,
            "sh" | "bash" | "bat" | "cmd" | "ps1" => Kind::Script,
            "exe" | "msi" | "app" | "appimage" | "deb" | "rpm" | "apk" | "jar" | "bin" | "dll" | "so" => Kind::Program,
            "iso" | "img" | "dmg" | "vhd" | "vmdk" => Kind::Disc,
            "ttf" | "otf" | "woff" | "woff2" => Kind::Font,
            _ => Kind::Other,
        }
    }

    fn color(self) -> Option<Color32> {
        let c: u32 = match self {
            Kind::Picture => 0x0e93a8,
            Kind::Video => 0x8b55d6,
            Kind::Audio => 0xd5478a,
            Kind::Archive => 0xb57f17,
            Kind::Pdf => 0xd93a35,
            Kind::Document => 0x2f6fdb,
            Kind::Text => 0x6b7686,
            Kind::Sheet => 0x198a4b,
            Kind::Slides => 0xd8601f,
            Kind::Code => 0x5560d4,
            Kind::Script => 0x3d4756,
            Kind::Program => 0x4f5d73,
            Kind::Disc => 0x7a6a9c,
            Kind::Font => 0x8a5a44,
            Kind::Other => return None,
        };
        Some(Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8))
    }
}

/// A page in the colour of its kind with the symbol everyone knows for it: hills for a picture, a
/// play mark for a video, a zipper for an archive. Large ones also carry the extension.
pub fn file(p: &Painter, r: Rect, ext: &str, line: Color32) {
    let kind = Kind::of(ext);
    let color = kind.color();
    let u = r.width() / 16.0;
    let at = |x: f32, y: f32| pos2(r.min.x + x * u, r.min.y + y * u);
    let page = vec![at(2.0, 0.5), at(10.0, 0.5), at(14.0, 4.5), at(14.0, 15.5), at(2.0, 15.5)];
    let corner = vec![at(10.0, 0.5), at(14.0, 4.5), at(10.0, 4.5)];
    match color {
        Some(color) => {
            p.add(Shape::convex_polygon(page, color, Stroke::NONE));
            p.add(Shape::convex_polygon(corner, Color32::from_white_alpha(100), Stroke::NONE));
        }
        // nothing is known about it: an empty page
        None => {
            let stroke = Stroke::new((1.0 * u).clamp(1.0, 2.0), line);
            p.add(Shape::convex_polygon(page, line.gamma_multiply(0.12), stroke));
            p.add(Shape::convex_polygon(corner, Color32::TRANSPARENT, stroke));
        }
    }
    let ink = if color.is_some() { Color32::WHITE } else { line };
    let large = r.width() >= 40.0;
    // the symbol lives in a square of 10 by 10, above the extension where there is room for one
    // PDF is its own symbol, so it needs no second word under it
    let labelled = large && !ext.is_empty() && ext.len() <= 4 && !matches!(kind, Kind::Font | Kind::Pdf);
    let (side, middle) = if labelled { (6.8, 7.2) } else { (8.6, 9.8) };
    symbol(p, kind, at(8.0 - side / 2.0, middle - side / 2.0), side * u / 10.0, ink);
    if labelled {
        p.text(at(8.0, 13.1), Align2::CENTER_CENTER, ext.to_uppercase(), FontId::proportional(2.8 * u), ink);
    }
}

fn symbol(p: &Painter, kind: Kind, origin: Pos2, s: f32, ink: Color32) {
    let at = |x: f32, y: f32| origin + vec2(x * s, y * s);
    let stroke = Stroke::new((1.1 * s).max(1.2), ink);
    let line = |points: &[(f32, f32)]| {
        p.add(Shape::line(points.iter().map(|&(x, y)| at(x, y)).collect::<Vec<Pos2>>(), stroke));
    };
    let solid = |points: &[(f32, f32)]| {
        p.add(Shape::convex_polygon(points.iter().map(|&(x, y)| at(x, y)).collect::<Vec<Pos2>>(), ink, Stroke::NONE));
    };
    let block = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_filled(Rect::from_min_max(at(x0, y0), at(x1, y1)), CornerRadius::ZERO, ink);
    };
    let frame = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_stroke(Rect::from_min_max(at(x0, y0), at(x1, y1)), CornerRadius::same(s.min(3.0) as u8), stroke, StrokeKind::Middle);
    };
    match kind {
        Kind::Picture => {
            p.circle_filled(at(2.6, 2.4), 1.4 * s, ink);
            solid(&[(0.0, 9.0), (3.5, 4.5), (7.0, 9.0)]);
            solid(&[(3.8, 9.0), (7.0, 3.2), (10.2, 9.0)]);
        }
        Kind::Video => solid(&[(2.2, 0.8), (9.4, 5.0), (2.2, 9.2)]),
        Kind::Audio => {
            p.circle_filled(at(3.0, 7.8), 2.1 * s, ink);
            line(&[(4.6, 7.8), (4.6, 0.8), (8.8, 2.4), (8.8, 4.2)]);
        }
        // a zipper with its pull
        Kind::Archive => {
            for (k, y) in [-1.0, 0.6, 2.2, 3.8].into_iter().enumerate() {
                let x = if k % 2 == 0 { 3.4 } else { 5.0 };
                block(x, y, x + 1.6, y + 1.6);
            }
            frame(3.4, 6.2, 6.6, 9.8);
        }
        Kind::Pdf => {
            p.text(at(5.0, 5.0), Align2::CENTER_CENTER, "PDF", FontId::proportional(5.6 * s), ink);
        }
        Kind::Document | Kind::Text => {
            for (y, to) in [(1.0, 10.0), (3.7, 10.0), (6.4, 10.0), (9.1, 6.0)] {
                line(&[(0.0, y), (to, y)]);
            }
        }
        Kind::Sheet => {
            frame(0.3, 0.8, 9.7, 9.2);
            line(&[(0.3, 3.6), (9.7, 3.6)]);
            line(&[(0.3, 6.4), (9.7, 6.4)]);
            line(&[(3.8, 3.6), (3.8, 9.2)]);
        }
        // a pie chart with its slice drawn out
        Kind::Slides => {
            let around = |from: f32, to: f32, cx: f32, cy: f32| {
                let mut points = vec![(cx, cy)];
                points.extend((0..=8).map(|i| {
                    let a = from + (to - from) * i as f32 / 8.0;
                    (cx + 4.4 * a.cos(), cy + 4.4 * a.sin())
                }));
                points
            };
            use std::f32::consts::{FRAC_PI_2, PI, TAU};
            solid(&around(0.0, PI, 4.6, 5.4));
            solid(&around(PI, PI + FRAC_PI_2, 4.6, 5.4));
            solid(&around(TAU - FRAC_PI_2, TAU, 5.8, 4.2));
        }
        Kind::Code => {
            line(&[(2.6, 2.2), (0.0, 5.0), (2.6, 7.8)]);
            line(&[(7.4, 2.2), (10.0, 5.0), (7.4, 7.8)]);
            line(&[(6.0, 1.2), (4.0, 8.8)]);
        }
        Kind::Script => {
            line(&[(0.5, 1.8), (4.2, 5.0), (0.5, 8.2)]);
            line(&[(5.2, 8.6), (10.0, 8.6)]);
        }
        // a window with its title bar
        Kind::Program => {
            frame(0.3, 0.8, 9.7, 9.2);
            block(0.3, 0.8, 9.7, 3.4);
        }
        Kind::Disc => {
            p.circle_stroke(at(5.0, 5.0), 4.6 * s, stroke);
            p.circle_filled(at(5.0, 5.0), 1.5 * s, ink);
        }
        Kind::Font => {
            p.text(at(5.0, 5.0), Align2::CENTER_CENTER, "Aa", FontId::proportional(8.0 * s), ink);
        }
        Kind::Other => {}
    }
}

const COPPER: Color32 = Color32::from_rgb(0xa4, 0x47, 0x1f);
const FOLDER: Color32 = Color32::from_rgb(0xf5, 0xbb, 0x49);
const FOLDER_BACK: Color32 = Color32::from_rgb(0xd0, 0x92, 0x25);
const FOLDER_EDGE: Color32 = Color32::from_rgb(0xff, 0xd9, 0x8a);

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
            block(1.0, 4.8, 15.0, 13.8, FOLDER);
            // the lip of the front pocket
            p.line_segment([at(2.2, 6.0), at(13.8, 6.0)], Stroke::new((0.7 * u).max(1.0), FOLDER_EDGE));
        }
        Icon::Search => {
            p.circle_stroke(at(7.0, 7.0), 4.3 * u, stroke);
            line(&[(10.2, 10.2), (13.8, 13.8)]);
        }
        Icon::File => {
            line(&[(3.5, 1.5), (10.0, 1.5), (13.0, 4.5), (13.0, 14.5), (3.5, 14.5), (3.5, 1.5)]);
            line(&[(10.0, 1.5), (10.0, 4.5), (13.0, 4.5)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_files_get_their_kind() {
        for (ext, kind) in [("jpg", Kind::Picture), ("mp4", Kind::Video), ("mp3", Kind::Audio), ("rar", Kind::Archive), ("pdf", Kind::Pdf), ("docx", Kind::Document), ("txt", Kind::Text), ("csv", Kind::Sheet), ("pptx", Kind::Slides), ("rs", Kind::Code), ("sh", Kind::Script), ("exe", Kind::Program), ("iso", Kind::Disc), ("ttf", Kind::Font), ("", Kind::Other)] {
            assert_eq!(Kind::of(ext), kind, "{ext:?}");
        }
    }
}
