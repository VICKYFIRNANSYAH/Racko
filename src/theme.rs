// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Six themes and how egui wears them.

use eframe::egui::{self, Color32, CornerRadius, Stroke};

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    /// title and status bars
    pub bar: Color32,
    pub side: Color32,
    pub bg: Color32,
    pub line: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub select: Color32,
    pub hover: Color32,
    pub stripe: Color32,
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

#[allow(clippy::too_many_arguments)]
const fn palette(dark: bool, bar: u32, side: u32, bg: u32, line: u32, text: u32, dim: u32, accent: u32, select: u32, hover: u32, stripe: u32) -> Palette {
    Palette { dark, bar: hex(bar), side: hex(side), bg: hex(bg), line: hex(line), text: hex(text), dim: hex(dim), accent: hex(accent), select: hex(select), hover: hex(hover), stripe: hex(stripe) }
}

/// "Light" and "Dark" are translated; the other names are the same everywhere.
pub const THEMES: [(&str, Palette); 6] = [
    ("Light", palette(false, 0xf2f2f4, 0xf7f7f8, 0xffffff, 0xe4e4e7, 0x1b1b1f, 0x66666e, 0x0a66d0, 0xd3e6fb, 0xeeeff2, 0xf8f8fa)),
    ("Dark", palette(true, 0x1b1b1d, 0x232326, 0x1f1f22, 0x35353a, 0xececee, 0xa2a2aa, 0x5ab0ff, 0x17406b, 0x2d2d32, 0x242428)),
    ("Tembaga", palette(false, 0xf3e9e1, 0xf9f4ef, 0xfffdfb, 0xeadfd5, 0x2a1f1a, 0x75645a, 0xa4471f, 0xf7dccb, 0xf4ebe3, 0xfbf7f3)),
    ("Arang", palette(true, 0x191513, 0x221d1a, 0x1c1815, 0x3a312b, 0xf0e9e4, 0xb0a29a, 0xf08a55, 0x553020, 0x2e2621, 0x221d19)),
    ("Pinus", palette(false, 0xe6efe8, 0xf2f7f3, 0xfdfffd, 0xd9e6dc, 0x17241b, 0x55695b, 0x20673c, 0xcde8d6, 0xe9f2eb, 0xf6faf7)),
    ("Tinta", palette(true, 0x11131f, 0x181b29, 0x141623, 0x2c3048, 0xe8e9f5, 0x9ea2bf, 0x8f9dff, 0x29306b, 0x222640, 0x191c2c)),
];

/// `choice` as in the settings: 0 follows the system.
pub fn pick(choice: usize, system_dark: bool) -> Palette {
    match choice {
        1..=6 => THEMES[choice - 1].1,
        _ => THEMES[system_dark as usize].1,
    }
}

pub fn apply(ctx: &egui::Context, p: Palette) {
    let theme = if p.dark { egui::Theme::Dark } else { egui::Theme::Light };
    ctx.set_theme(theme);
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.override_text_color = Some(p.text);
    v.panel_fill = p.bg;
    v.window_fill = p.bg;
    v.extreme_bg_color = p.bg;
    v.window_stroke = Stroke::new(1.0, p.line);
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.select;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    for (state, fill, line) in [(&mut w.inactive, p.side, p.line), (&mut w.hovered, p.hover, p.accent), (&mut w.active, p.select, p.accent), (&mut w.open, p.hover, p.line)] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, line);
        state.corner_radius = CornerRadius::same(6);
    }
    ctx.set_visuals_of(theme, v);
}

/// `color` let through by `transparency` percent.
pub fn glass(color: Color32, transparency: u8) -> Color32 {
    let alpha = 255 - (transparency.min(60) as u32 * 255 / 100) as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// The system's UI font where one is found; egui's own otherwise.
pub fn load_font(ctx: &egui::Context) {
    let candidates = [
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    ];
    if let Some(bytes) = candidates.iter().find_map(|f| std::fs::read(f).ok()) {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("system".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "system".into());
        ctx.set_fonts(fonts);
    }
}
