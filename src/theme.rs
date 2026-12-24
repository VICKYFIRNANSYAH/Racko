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
    /// cards and text fields, a step off the background
    pub raised: Color32,
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

#[allow(clippy::too_many_arguments)]
const fn palette(dark: bool, bar: u32, side: u32, bg: u32, line: u32, text: u32, dim: u32, accent: u32, select: u32, hover: u32, raised: u32) -> Palette {
    Palette { dark, bar: hex(bar), side: hex(side), bg: hex(bg), line: hex(line), text: hex(text), dim: hex(dim), accent: hex(accent), select: hex(select), hover: hex(hover), raised: hex(raised) }
}

/// "Light" and "Dark" are translated; the other names are the same everywhere.
pub const THEMES: [(&str, Palette); 6] = [
    // the two defaults: rack steel, with the copper of the logo
    ("Light", palette(false, 0xeceef2, 0xf4f5f7, 0xffffff, 0xe2e5ea, 0x1b2027, 0x5f6977, 0xa9491d, 0xfbe4d6, 0xeef0f4, 0xf5f6f8)),
    ("Dark", palette(true, 0x131518, 0x17191d, 0x1c1f24, 0x2d3139, 0xe9ebee, 0x949cab, 0xf2935c, 0x43301f, 0x282c34, 0x23262d)),
    ("Tembaga", palette(false, 0xf3e9e1, 0xf9f4ef, 0xfffdfb, 0xeadfd5, 0x2a1f1a, 0x75645a, 0xa4471f, 0xf7dccb, 0xf4ebe3, 0xf9f3ee)),
    ("Arang", palette(true, 0x191513, 0x221d1a, 0x1c1815, 0x3a312b, 0xf0e9e4, 0xb0a29a, 0xf08a55, 0x553020, 0x2e2621, 0x26201c)),
    ("Pinus", palette(false, 0xe6efe8, 0xf2f7f3, 0xfdfffd, 0xd9e6dc, 0x17241b, 0x55695b, 0x20673c, 0xcde8d6, 0xe9f2eb, 0xf3f8f4)),
    ("Tinta", palette(true, 0x11131f, 0x181b29, 0x141623, 0x2c3048, 0xe8e9f5, 0x9ea2bf, 0x8f9dff, 0x29306b, 0x222640, 0x1c1f30)),
];

impl Palette {
    /// Text on a button filled with the accent.
    pub fn on_accent(&self) -> Color32 {
        if self.dark { hex(0x17191d) } else { Color32::WHITE }
    }
}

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
    v.window_fill = p.raised;
    v.extreme_bg_color = p.bg;
    v.text_edit_bg_color = Some(p.raised);
    v.window_stroke = Stroke::new(1.0, p.line);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    let shade = Color32::from_black_alpha(if p.dark { 110 } else { 36 });
    v.window_shadow = egui::Shadow { offset: [0, 12], blur: 32, spread: 0, color: shade };
    v.popup_shadow = egui::Shadow { offset: [0, 6], blur: 18, spread: 0, color: shade };
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.select;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    let edge = p.dim.gamma_multiply(0.55);
    // `body` is what rails and check boxes are made of, `fill` what buttons are
    let box_fill = p.dim.gamma_multiply(0.32);
    for (state, body, fill, line) in [(&mut w.inactive, box_fill, p.hover, p.line), (&mut w.hovered, box_fill, p.hover, edge), (&mut w.active, p.select, p.select, p.accent), (&mut w.open, p.line, p.hover, p.line)] {
        state.bg_fill = body;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, line);
        state.corner_radius = CornerRadius::same(8);
    }
    ctx.set_visuals_of(theme, v);
    ctx.style_mut_of(theme, |s| {
        use egui::{FontFamily, FontId, TextStyle};
        s.spacing.button_padding = egui::vec2(12.0, 5.0);
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        s.text_styles.insert(TextStyle::Body, FontId::proportional(13.5));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(13.5));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
        s.text_styles.insert(TextStyle::Heading, FontId::new(20.0, FontFamily::Name("strong".into())));
    });
}

/// The heavier face, for headings and names that lead.
pub fn strong(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("strong".into()))
}

/// `color` let through by `transparency` percent.
pub fn glass(color: Color32, transparency: u8) -> Color32 {
    let alpha = 255 - (transparency.min(60) as u32 * 255 / 100) as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// The system's UI font where one is found; egui's own otherwise. "strong" is its heavier face.
pub fn load_font(ctx: &egui::Context) {
    let first = |files: &[&str]| files.iter().find_map(|f| std::fs::read(f).ok());
    let regular = first(&[
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "/System/Library/Fonts/SFNS.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ]);
    let heavy = first(&[
        "C:\\Windows\\Fonts\\seguisb.ttf",
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ]);
    let mut fonts = egui::FontDefinitions::default();
    if let Some(bytes) = regular {
        fonts.font_data.insert("system".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "system".into());
    }
    // the family always exists: text that asks for a missing one would stop the program
    let mut family = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    if let Some(bytes) = heavy {
        fonts.font_data.insert("system-strong".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        family.insert(0, "system-strong".into());
    }
    fonts.families.insert(egui::FontFamily::Name("strong".into()), family);
    ctx.set_fonts(fonts);
}
