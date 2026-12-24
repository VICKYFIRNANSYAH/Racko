// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Drawing: title bar with tabs, toolbar, sidebar, file list, path and status bars, dialogs.

use crate::app::{folder_name, Act, App, Dialog, Working};
use crate::fs::{self, SortBy};
use crate::i18n::{Lang, T};
use crate::icons::{self, Icon};
use crate::media::{self, Content};
use crate::{extras, ops, theme};
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::{self, pos2, vec2, Align, Align2, CornerRadius, FontId, Frame, Layout, Margin, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui};
use std::path::PathBuf;
use std::sync::atomic::Ordering::Relaxed;

const ROW: f32 = 28.0;

pub fn draw(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let glass = |c| theme::glass(c, app.config.transparency);
    let bar = Frame::new().fill(glass(p.bar));
    let content = Frame::new().fill(glass(p.bg));
    let side = Frame::new().fill(glass(p.side)).inner_margin(Margin::symmetric(8, 6));
    egui::Panel::top("title").frame(bar).show_separator_line(false).show(ui, |ui| title_bar(app, ui));
    egui::Panel::top("tools").frame(content.inner_margin(Margin::symmetric(10, 6))).show(ui, |ui| toolbar(app, ui));
    egui::Panel::bottom("status").frame(bar.inner_margin(Margin::symmetric(12, 4))).show(ui, |ui| status_bar(app, ui));
    if !app.tools_open {
        egui::Panel::bottom("path").frame(content.inner_margin(Margin::symmetric(10, 2))).show(ui, |ui| path_bar(app, ui));
    }
    egui::Panel::left("side").frame(side).resizable(false).exact_size(200.0).show(ui, |ui| sidebar(app, ui));
    if app.config.preview && !app.tools_open {
        egui::Panel::right("preview").frame(side.inner_margin(Margin::same(12))).resizable(true).default_size(260.0).size_range(180.0..=520.0).show(ui, |ui| preview(app, ui));
    }
    egui::CentralPanel::default().frame(content.inner_margin(Margin::symmetric(8, 0))).show(ui, |ui| {
        if app.tools_open {
            tools(app, ui);
        } else if app.map.is_some() {
            map(app, ui);
        } else if app.split.is_some() {
            panes(app, ui);
        } else {
            folder(app, ui);
        }
    });
    let ctx = ui.ctx().clone();
    drag_label(app, &ctx);
    progress_cards(app, &ctx);
    dialog(app, &ctx);
    settings(app, &ctx);
    resize_edges(&ctx);
}

fn folder(app: &mut App, ui: &mut Ui) {
    if app.config.grid {
        grid(app, ui);
    } else {
        list(app, ui);
    }
}

/// Two tabs side by side, in tab order. A press in the other pane makes it the active one, so
/// everything that works on "the tab" works on the pane last touched.
fn panes(app: &mut App, ui: &mut Ui) {
    let Some(other) = app.split else { return };
    let rect = ui.available_rect_before_wrap();
    let middle = rect.center().x;
    let halves = [rect.with_max_x(middle - 5.0), rect.with_min_x(middle + 5.0)];
    let mut shown = [app.active, other];
    shown.sort_unstable();
    let pressed = ui.input(|i| i.pointer.any_pressed().then(|| i.pointer.interact_pos()).flatten());
    if pressed.is_some_and(|at| halves.iter().zip(shown).any(|(h, tab)| tab == other && h.contains(at))) {
        app.split = Some(app.active);
        app.active = other;
    }
    let active = app.active;
    for (half, tab) in halves.into_iter().zip(shown) {
        app.active = tab;
        ui.scope_builder(egui::UiBuilder::new().max_rect(half).id_salt(("pane", tab)), |ui| {
            ui.set_clip_rect(half.intersect(ui.clip_rect()));
            let color = if tab == active { app.palette.accent } else { app.palette.dim };
            ui.add(egui::Label::new(RichText::new(app.tab().path.display().to_string()).size(12.0).color(color)).truncate());
            folder(app, ui);
        });
        app.active = active;
    }
    ui.painter().vline(middle, rect.y_range(), Stroke::new(1.0, app.palette.line));
}

/// While files are dragged, `rect` takes them into `folder`.
fn drop_target(app: &mut App, ui: &Ui, rect: Rect, folder: &std::path::Path) {
    if !app.dragging.is_empty() && ui.rect_contains_pointer(rect) && !app.dragging.iter().any(|d| d == folder) {
        app.drop_on = Some(folder.to_path_buf());
        ui.painter().rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.5, app.palette.accent), StrokeKind::Inside);
    }
}

fn drag_label(app: &App, ctx: &egui::Context) {
    let (Some(first), Some(at)) = (app.dragging.first(), ctx.pointer_latest_pos()) else { return };
    let text = if app.dragging.len() > 1 { format!("{} (+{})", folder_name(first), app.dragging.len() - 1) } else { folder_name(first) };
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    egui::Area::new(egui::Id::unique("drag")).order(egui::Order::Tooltip).fixed_pos(at + vec2(14.0, 8.0)).interactable(false).show(ctx, |ui| {
        Frame::popup(&ui.ctx().global_style()).show(ui, |ui| ui.label(text));
    });
}

/// A square button with a drawn icon.
fn icon_button(ui: &mut Ui, app: &App, icon: Icon, enabled: bool, tip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && (resp.hovered() || resp.has_focus()) {
        ui.painter().rect_filled(rect, CornerRadius::same(6), app.palette.hover);
    }
    let color = if enabled { app.palette.text } else { app.palette.dim.gamma_multiply(0.5) };
    icons::paint(ui.painter(), icon, Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), color);
    let resp = if tip.is_empty() { resp } else { resp.on_hover_text(tip) };
    enabled && resp.clicked()
}

fn text(ui: &Ui, clip: Rect, at: egui::Pos2, align: Align2, s: &str, size: f32, color: egui::Color32) {
    ui.painter().with_clip_rect(clip.intersect(ui.clip_rect())).text(at, align, s, FontId::proportional(size), color);
}

fn title_bar(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let ctx = ui.ctx().clone();
    let (bar, drag) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click_and_drag());
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    if drag.double_clicked() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    } else if drag.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    icons::logo(ui.painter(), Rect::from_center_size(pos2(bar.left() + 22.0, bar.center().y), vec2(20.0, 20.0)));
    // tabs share what the logo and the window buttons leave
    let room = bar.width() - 44.0 - 3.0 * 46.0 - 60.0;
    let width = (room / app.tabs.len() as f32).clamp(60.0, 180.0);
    let mut x = bar.left() + 44.0;
    for i in 0..app.tabs.len() {
        let r = Rect::from_min_size(pos2(x, bar.top() + 6.0), vec2(width - 2.0, bar.height() - 6.0));
        let resp = ui.interact(r, ui.scope_id().with(("tab", i)), Sense::click());
        let on = i == app.active;
        if on || resp.hovered() {
            let radius = CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 };
            ui.painter().rect_filled(r, radius, if on { p.bg } else { p.hover });
        }
        let pinned = i < app.config.pinned;
        let mark = if pinned { Icon::Pin } else { Icon::Folder };
        icons::paint(ui.painter(), mark, Rect::from_center_size(pos2(r.left() + 16.0, r.center().y), vec2(15.0, 15.0)), p.text);
        let label = Rect::from_min_max(pos2(r.left() + 29.0, r.top()), pos2(r.right() - 24.0, r.bottom()));
        text(ui, label, pos2(label.left(), r.center().y), Align2::LEFT_CENTER, &app.tabs[i].title(), 13.0, if on { p.text } else { p.dim });
        let cross = Rect::from_center_size(pos2(r.right() - 13.0, r.center().y), vec2(16.0, 16.0));
        let close = (!pinned).then(|| ui.interact(cross, ui.scope_id().with(("tab-close", i)), Sense::click()));
        if let Some(close) = &close {
            if close.hovered() {
                ui.painter().rect_filled(cross, CornerRadius::same(4), p.select);
            }
            icons::paint(ui.painter(), Icon::Close, cross.shrink(3.0), p.dim);
        }
        let folder = app.tabs[i].path.clone();
        drop_target(app, ui, r, &folder);
        if close.is_some_and(|c| c.clicked()) || resp.middle_clicked() {
            app.acts.push(Act::CloseTab(i));
        } else if resp.clicked() {
            app.acts.push(Act::SwitchTab(i));
        }
        resp.context_menu(|ui| {
            menu_item(app, ui, if pinned { T::Unpin } else { T::Pin }, Act::TogglePin(i));
            if !pinned {
                menu_item(app, ui, T::CloseTab, Act::CloseTab(i));
            }
        });
        x += width;
    }
    let plus = Rect::from_min_size(pos2(x + 4.0, bar.top() + 7.0), vec2(30.0, 28.0));
    let home = app.tab().path.clone();
    ui.scope_builder(egui::UiBuilder::new().max_rect(plus), |ui| {
        if icon_button(ui, app, Icon::Plus, true, app.text(T::NewTab)) {
            app.acts.push(Act::NewTab(home));
        }
    });
    let buttons = [(Icon::Close, egui::ViewportCommand::Close), (Icon::Maximize, egui::ViewportCommand::Maximized(!maximized)), (Icon::Minimize, egui::ViewportCommand::Minimized(true))];
    for (k, (icon, command)) in buttons.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(bar.right() - 46.0 * (k as f32 + 1.0), bar.top()), vec2(46.0, 32.0));
        let resp = ui.interact(r, ui.scope_id().with(("caption", k)), Sense::click());
        let red = resp.hovered() && icon == Icon::Close;
        if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::ZERO, if red { egui::Color32::from_rgb(0xc4, 0x2b, 0x1c) } else { p.hover });
        }
        icons::paint(ui.painter(), icon, Rect::from_center_size(r.center(), vec2(13.0, 13.0)), if red { egui::Color32::WHITE } else { p.text });
        if resp.clicked() {
            ctx.send_viewport_cmd(command);
        }
    }
}

/// A window without the system's frame still has to be resizable.
fn resize_edges(ctx: &egui::Context) {
    use egui::{CursorIcon as C, ResizeDirection as D};
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let Some(at) = ctx.input(|i| i.pointer.hover_pos()) else { return };
    let r = ctx.viewport_rect();
    let (w, e, n, s) = (at.x < r.left() + 5.0, at.x > r.right() - 5.0, at.y < r.top() + 4.0, at.y > r.bottom() - 5.0);
    let found = match (n, s, w, e) {
        (true, _, true, _) => (D::NorthWest, C::ResizeNorthWest),
        (true, _, _, true) => (D::NorthEast, C::ResizeNorthEast),
        (_, true, true, _) => (D::SouthWest, C::ResizeSouthWest),
        (_, true, _, true) => (D::SouthEast, C::ResizeSouthEast),
        (true, ..) => (D::North, C::ResizeNorth),
        (_, true, ..) => (D::South, C::ResizeSouth),
        (_, _, true, _) => (D::West, C::ResizeWest),
        (_, _, _, true) => (D::East, C::ResizeEast),
        _ => return,
    };
    ctx.set_cursor_icon(found.1);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(found.0));
    }
}

fn toolbar(app: &mut App, ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let t = app.tab();
        let (back, forward, up) = (t.can_back(), t.can_forward(), t.path.parent().is_some());
        if icon_button(ui, app, Icon::Back, back, app.text(T::Back)) {
            app.acts.push(Act::Back);
        }
        if icon_button(ui, app, Icon::Forward, forward, app.text(T::Forward)) {
            app.acts.push(Act::Forward);
        }
        if icon_button(ui, app, Icon::Up, up, app.text(T::Up)) {
            app.acts.push(Act::Up);
        }
        ui.add_space(8.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, app, Icon::Settings, true, app.text(T::Settings)) {
                app.settings_open = true;
            }
            ui.add_space(6.0);
            let hint = app.text(T::Search);
            let active = app.active;
            let search_id = egui::Id::unique("search-box");
            let search = ui.add(egui::TextEdit::singleline(&mut app.tabs[active].search).hint_text(hint).id(search_id).desired_width(220.0).margin(Margin::symmetric(8, 5)));
            if search.changed() {
                app.acts.push(Act::Resort);
            }
            // Enter goes into the subfolders, Ctrl+Enter over every drive
            if search.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                app.acts.push(Act::Search(ui.input(|i| i.modifiers.command)));
            }
            search.on_hover_text(app.text(T::SearchTip));
            if std::mem::take(&mut app.focus_search) {
                ui.memory_mut(|m| m.request_focus(search_id));
            }
            ui.add_space(6.0);
            if icon_button(ui, app, Icon::Wrench, true, app.text(T::Tools)) {
                app.tools_open = !app.tools_open;
            }
            if icon_button(ui, app, Icon::NewFolder, !app.tools_open, app.text(T::NewFolder)) {
                app.acts.push(Act::NewFolder);
            }
            if icon_button(ui, app, Icon::Split, !app.tools_open, app.text(T::Split)) {
                app.acts.push(Act::ToggleSplit);
            }
            if icon_button(ui, app, Icon::Preview, !app.tools_open, app.text(T::Preview)) {
                app.config.preview = !app.config.preview;
            }
            let (icon, tip) = if app.config.grid { (Icon::List, T::Details) } else { (Icon::Grid, T::Thumbnails) };
            if icon_button(ui, app, icon, !app.tools_open, app.text(tip)) {
                app.config.grid = !app.config.grid;
            }
            if icon_button(ui, app, Icon::Refresh, true, app.text(T::Refresh)) {
                app.acts.push(Act::Refresh);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| title_or_address(app, ui));
        });
    });
}

fn title_or_address(app: &mut App, ui: &mut Ui) {
    if let Some(typed) = &mut app.address {
        let r = ui.add(egui::TextEdit::singleline(typed).desired_width(f32::INFINITY));
        if r.lost_focus() {
            if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let path = PathBuf::from(typed.trim());
                if path.is_dir() {
                    app.acts.push(Act::Go(path));
                }
            }
            app.address = None;
        } else {
            r.request_focus();
        }
        return;
    }
    let title = if app.tools_open { app.text(T::Tools).to_string() } else { app.tab().title() };
    if ui.add(egui::Label::new(RichText::new(title).size(16.0).strong()).truncate().sense(Sense::click())).clicked() {
        app.address = Some(app.tab().path.display().to_string());
    }
}

fn path_bar(app: &mut App, ui: &mut Ui) {
    let parts: Vec<PathBuf> = app.tab().path.ancestors().map(PathBuf::from).collect();
    egui::ScrollArea::horizontal().stick_to_right(true).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (k, part) in parts.into_iter().rev().enumerate() {
                if k > 0 {
                    ui.label(RichText::new("›").color(app.palette.dim));
                }
                let name = folder_name(&part);
                let part_button = ui.add(egui::Button::new(RichText::new(name).size(12.5)).frame(false));
                drop_target(app, ui, part_button.rect, &part);
                if part_button.clicked() {
                    app.acts.push(Act::Go(part));
                }
            }
        });
    });
}

fn status_bar(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let decimal = app.config.lang.decimal();
    ui.horizontal(|ui| {
        ui.set_min_height(18.0);
        ui.style_mut().override_font_id = Some(FontId::proportional(12.0));
        let t = app.tab();
        ui.label(RichText::new(format!("{} {}", t.view.len(), app.text(T::Items))).color(p.dim));
        if t.searching {
            ui.add(egui::Spinner::new().size(12.0));
        }
        if !t.selected.is_empty() {
            let bytes: u64 = t.entries.iter().filter(|e| !e.dir && t.selected.contains(&e.name)).map(|e| e.size).sum();
            ui.label(format!("· {} {} ({})", t.selected.len(), app.text(T::Selected), fs::size(bytes, decimal)));
        }
        if app.sizes_busy() {
            ui.add(egui::Spinner::new().size(12.0));
        }
        if let Some(m) = &app.message {
            ui.add_space(12.0);
            ui.add(egui::Label::new(RichText::new(m).color(p.accent)).truncate());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let path = &app.tab().path;
            if let Some(d) = app.drives.iter().filter(|d| path.starts_with(&d.mount)).max_by_key(|d| d.mount.as_os_str().len()) {
                ui.label(RichText::new(format!("{} {}", fs::size(d.free, decimal), app.text(T::Free))).color(p.dim));
            }
        });
    });
}

/// How long the job has run before it is shown: quick ones should not flash.
const CARD_DELAY: std::time::Duration = std::time::Duration::from_millis(250);

/// A bar that shows how far the job is, or, when that is not known, that it is busy.
fn bar(ui: &mut Ui, done: Option<f32>, moving: bool, p: theme::Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
    let round = CornerRadius::same(5);
    ui.painter().rect_filled(rect, round, p.hover);
    let time = ui.input(|i| i.time) as f32;
    let fill = match done {
        Some(done) => Rect::from_min_size(rect.min, vec2(rect.width() * done.clamp(0.0, 1.0), rect.height())),
        // a piece that runs from side to side
        None => {
            let piece = rect.width() * 0.3;
            let at = if moving { 0.5 - 0.5 * (time * 2.5).cos() } else { 0.0 };
            Rect::from_min_size(pos2(rect.left() + (rect.width() - piece) * at, rect.top()), vec2(piece, rect.height()))
        }
    };
    ui.painter().rect_filled(fill, round, if moving { p.accent } else { p.dim });
    // light running over what is done, so that a slow copy is still seen to live
    if moving && done.is_some() && fill.width() > 24.0 {
        let glint = 60.0;
        let x = fill.left() + (time * 140.0) % (fill.width() + glint) - glint;
        let shine = Rect::from_min_size(pos2(x, fill.top()), vec2(glint, fill.height())).intersect(fill);
        if shine.width() > 0.0 {
            ui.painter().rect_filled(shine, round, egui::Color32::from_white_alpha(70));
        }
    }
}

fn duration(seconds: u64) -> String {
    if seconds >= 3600 {
        format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

/// What is being copied, moved or packed, one card for each job: how far, how fast, and the way
/// to stop it.
fn progress_cards(app: &App, ctx: &egui::Context) {
    let shown: Vec<&Working> = app.jobs.iter().filter(|w| w.meter.started.elapsed() >= CARD_DELAY || w.run.progress.pause.load(Relaxed)).collect();
    if shown.is_empty() {
        return;
    }
    let waiting = app.queue.len();
    egui::Area::new(egui::Id::unique("progress")).order(egui::Order::Foreground).anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -40.0)).show(ctx, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        for (i, working) in shown.iter().enumerate() {
            let waiting = if i + 1 == shown.len() { waiting } else { 0 };
            ui.push_id(i, |ui| job_card(app, ui, working, waiting));
        }
    });
    if shown.iter().any(|w| !w.run.progress.pause.load(Relaxed)) {
        ctx.request_repaint();
    }
}

fn job_card(app: &App, ui: &mut Ui, working: &Working, waiting: usize) {
    let progress = &working.run.progress;
    let meter = &working.meter;
    let paused = progress.pause.load(Relaxed);
    let p = app.palette;
    let decimal = app.config.lang.decimal();
    let cancelled = progress.cancel.load(Relaxed);
    let (bytes, total) = (progress.bytes.load(Relaxed), progress.total.load(Relaxed));
    let (files, items) = (progress.files.load(Relaxed), progress.items.load(Relaxed));
    let done = if total > 0 {
        Some(bytes as f32 / total as f32)
    } else {
        (items > 1).then(|| files as f32 / items as f32)
    };
    let what = if cancelled {
        app.text(T::Cancelling).to_string()
    } else {
        let what = app.text(meter.what);
        match &meter.place {
            Some(place) => format!("{what} → {place}"),
            None => what.to_string(),
        }
    };
    let mut facts = Vec::new();
    if paused {
        facts.push(app.text(T::Paused).to_string());
    }
    if total > 0 {
        facts.push(format!("{} / {}", fs::size(bytes.min(total), decimal), fs::size(total, decimal)));
    } else if items > 1 {
        facts.push(format!("{} / {items}", files.min(items)));
    } else if bytes > 0 {
        facts.push(fs::size(bytes, decimal));
    }
    if meter.speed >= 1.0 && !paused {
        facts.push(format!("{}/s", fs::size(meter.speed as u64, decimal)));
        if total > bytes {
            facts.push(format!("{} {}", duration(((total - bytes) as f64 / meter.speed).ceil() as u64), app.text(T::TimeLeft)));
        }
    }
    let current = progress.current.lock().map(|c| c.clone()).unwrap_or_default();
    Frame::popup(&ui.ctx().global_style()).inner_margin(Margin::same(14)).corner_radius(CornerRadius::same(10)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.set_width(360.0);
        ui.horizontal(|ui| {
            if !paused {
                ui.add(egui::Spinner::new().size(14.0).color(p.accent));
            }
            ui.add(egui::Label::new(RichText::new(what).strong()).truncate());
            if let Some(done) = done {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(RichText::new(format!("{}%", (done.clamp(0.0, 1.0) * 100.0) as u8)).strong()));
            }
        });
        if !current.is_empty() {
            ui.add(egui::Label::new(RichText::new(current).size(12.0).color(p.dim)).truncate());
        }
        ui.add_space(2.0);
        bar(ui, done, !paused, p);
        ui.add(egui::Label::new(RichText::new(facts.join(" · ")).size(12.0).color(p.dim)).truncate());
        ui.horizontal(|ui| {
            if waiting > 0 {
                ui.label(RichText::new(format!("+{waiting} {}", app.text(T::Waiting))).size(12.0).color(p.dim));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled(!cancelled, egui::Button::new(app.text(T::Cancel))).clicked() {
                    progress.cancel.store(true, Relaxed);
                }
                if ui.add_enabled(!cancelled, egui::Button::new(app.text(if paused { T::Resume } else { T::Pause }))).clicked() {
                    progress.pause.store(!paused, Relaxed);
                }
            });
        });
    });
}

fn side_row(app: &App, ui: &mut Ui, icon: Icon, label: &str, path: &PathBuf) -> Response {
    let p = app.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let here = !app.tools_open && app.tab().path == *path;
    if here || resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(7), if here { p.select } else { p.hover });
    }
    icons::paint(ui.painter(), icon, Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(15.0, 15.0)), p.accent);
    text(ui, rect, pos2(rect.left() + 32.0, rect.center().y), Align2::LEFT_CENTER, label, 13.5, p.text);
    resp
}

fn sidebar(app: &mut App, ui: &mut Ui) {
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        let heading = |app: &App, ui: &mut Ui, h: T| {
            ui.add_space(8.0);
            ui.label(RichText::new(app.text(h)).size(11.5).strong().color(app.palette.dim));
        };
        heading(app, ui, T::Favorites);
        let places: Vec<(Icon, String, PathBuf)> = app.places.iter().map(|(t, i, p)| (*i, app.text(*t).to_string(), p.clone())).collect();
        for (icon, label, path) in places {
            let resp = side_row(app, ui, icon, &label, &path);
            side_input(app, ui, resp, path);
        }
        for path in app.config.favorites.clone() {
            let resp = side_row(app, ui, Icon::Star, &folder_name(&path), &path);
            resp.context_menu(|ui| menu_item(app, ui, T::RemoveFavorite, Act::Unfavorite(path.clone())));
            side_input(app, ui, resp, path);
        }
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(rect, CornerRadius::same(7), app.palette.hover);
        }
        icons::paint(ui.painter(), Icon::Bin, Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(15.0, 15.0)), app.palette.accent);
        text(ui, rect, pos2(rect.left() + 32.0, rect.center().y), Align2::LEFT_CENTER, app.text(T::Bin), 13.5, app.palette.text);
        if resp.clicked() {
            app.acts.push(Act::OpenBin);
        }
        if !app.drives.is_empty() {
            heading(app, ui, T::Locations);
        }
        let drives: Vec<(String, PathBuf)> = app.drives.iter().map(|d| (d.label.clone(), d.mount.clone())).collect();
        for (label, mount) in drives {
            tree(app, ui, Icon::Drive, &label, mount, 0);
        }
    });
}

fn side_input(app: &mut App, ui: &Ui, resp: Response, path: PathBuf) {
    drop_target(app, ui, resp.rect, &path);
    if resp.middle_clicked() {
        app.acts.push(Act::NewTab(path));
    } else if resp.clicked() {
        app.acts.push(Act::Go(path));
    }
}

/// A row of the folder tree and, when it is open, the folders inside it.
fn tree(app: &mut App, ui: &mut Ui, icon: Icon, label: &str, path: PathBuf, depth: usize) {
    let p = app.palette;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let here = !app.tools_open && app.tab().path == path;
    if here || resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(7), if here { p.select } else { p.hover });
    }
    let left = rect.left() + depth.min(8) as f32 * 12.0;
    let arrow = Rect::from_center_size(pos2(left + 8.0, rect.center().y), vec2(16.0, ROW));
    let toggle = ui.interact(arrow, ui.scope_id().with(("twist", &path)), Sense::click());
    let open = app.tree.contains_key(&path);
    icons::paint(ui.painter(), if open { Icon::ChevronDown } else { Icon::Chevron }, Rect::from_center_size(arrow.center(), vec2(10.0, 10.0)), p.dim);
    icons::paint(ui.painter(), icon, Rect::from_center_size(pos2(left + 24.0, rect.center().y), vec2(14.0, 14.0)), p.accent);
    text(ui, rect, pos2(left + 37.0, rect.center().y), Align2::LEFT_CENTER, label, 13.0, p.text);
    if toggle.clicked() {
        app.acts.push(Act::Expand(path.clone()));
    } else {
        side_input(app, ui, resp, path.clone());
    }
    if let Some(Some(inside)) = app.tree.get(&path) {
        for child in inside.clone() {
            tree(app, ui, Icon::Folder, &folder_name(&child), child, depth + 1);
        }
    }
}

/// Where the columns start: name, size, type, modified. A narrow list drops the type column.
fn columns(r: Rect, widths: [u16; 3]) -> [f32; 4] {
    let [size, kind, date] = widths.map(f32::from);
    let modified = r.right() - date;
    let kind_x = modified - if r.width() > 560.0 { kind } else { 0.0 };
    [r.left(), kind_x - size, kind_x, modified]
}

/// Green for what changed in the last three hours.
fn recent(e: &fs::Entry) -> bool {
    e.modified.and_then(|m| m.elapsed().ok()).is_some_and(|age| age.as_secs() < 3 * 3600)
}

fn name_color(app: &App, e: &fs::Entry, folder: &std::path::Path) -> egui::Color32 {
    let p = app.palette;
    let cut = app.clip.as_ref().is_some_and(|c| c.cut && c.paths.contains(&folder.join(&e.name)));
    if e.hidden || cut {
        p.dim
    } else if recent(e) {
        if p.dark { egui::Color32::from_rgb(0x6c, 0xcb, 0x6c) } else { egui::Color32::from_rgb(0x0f, 0x72, 0x0f) }
    } else {
        p.text
    }
}

/// What a row or a cell of the grid answers to.
fn item_input(app: &mut App, ui: &Ui, resp: Response, rect: Rect, row: usize) {
    let t = app.tab();
    let e = &t.entries[t.view[row]];
    let selected = t.selected.contains(&e.name);
    let path = t.path.join(&e.name);
    let dir = e.dir.then(|| path.clone());
    if let Some(d) = &dir {
        drop_target(app, ui, rect, d);
    }
    if resp.drag_started_by(egui::PointerButton::Primary) {
        app.dragging = if selected { app.selected_paths() } else { vec![path] };
    }
    if resp.double_clicked() {
        app.acts.push(Act::Activate(row));
    } else if resp.clicked() {
        app.acts.push(Act::Click(row, ui.input(|i| i.modifiers)));
    } else if resp.middle_clicked() {
        if let Some(d) = &dir {
            app.acts.push(Act::NewTab(d.clone()));
        }
    } else if resp.secondary_clicked() && !selected {
        app.acts.push(Act::Click(row, egui::Modifiers::NONE));
    }
    resp.context_menu(|ui| row_menu(app, ui, row, dir));
}

/// Loading, an error or "empty", with the menu of the folder itself.
fn nothing_to_show(app: &mut App, ui: &mut Ui) -> bool {
    let t = app.tab();
    if !t.view.is_empty() {
        return false;
    }
    let loading = t.loading();
    let message = if loading { app.text(T::Loading).to_string() } else { t.error.clone().unwrap_or_else(|| app.text(T::Empty).to_string()) };
    let rest = ui.available_rect_before_wrap();
    if loading {
        let at = Rect::from_center_size(pos2(rest.center().x, rest.top() + 30.0), vec2(22.0, 22.0));
        ui.put(at, egui::Spinner::new().size(22.0).color(app.palette.accent));
    }
    let blank = ui.interact(rest, ui.scope_id().with("blank"), Sense::click());
    blank.context_menu(|ui| background_menu(app, ui));
    ui.painter().text(pos2(rest.center().x, rest.top() + 60.0), Align2::CENTER_CENTER, message, FontId::proportional(14.0), app.palette.dim);
    true
}

/// The room under the last row: a click there clears the selection and has the folder's menu.
fn blank_space<R>(app: &mut App, ui: &mut Ui, list: &egui::scroll_area::ScrollAreaOutput<R>) {
    let view = list.inner_rect;
    let rest = view.with_min_y((view.top() + list.content_size.y - list.state.clamped_offset().y).max(view.top()));
    if rest.height() > 1.0 {
        let blank = ui.interact(rest, ui.scope_id().with("blank"), Sense::click());
        if blank.clicked() {
            app.tab_mut().selected.clear();
        }
        blank.context_menu(|ui| background_menu(app, ui));
    }
}

/// The scroll position that brings `top..top + height` into view.
fn scroll_for(ui: &Ui, key: &str, top: f32, height: f32) -> Option<f32> {
    let view = ui.available_height();
    let offset = ui.ctx().data(|d| d.get_temp::<f32>(egui::Id::unique(key)).unwrap_or(0.0));
    if top < offset || top == 0.0 {
        Some(top)
    } else {
        (top + height > offset + view).then(|| top + height - view)
    }
}

const CELL: egui::Vec2 = vec2(112.0, 128.0);

fn grid(app: &mut App, ui: &mut Ui) {
    if nothing_to_show(app, ui) {
        return;
    }
    let p = app.palette;
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let per_row = ((ui.available_width() / CELL.x) as usize).max(1);
    app.per_row = per_row;
    let n = app.tab().view.len();
    let scroll_to = app.tab_mut().scroll_to.take();
    let mut area = egui::ScrollArea::vertical().auto_shrink(false).id_salt(("grid", app.active));
    let key = format!("grid-offset-{}", app.active);
    if let Some(offset) = scroll_to.and_then(|row| scroll_for(ui, &key, (row / per_row) as f32 * CELL.y, CELL.y)) {
        area = area.vertical_scroll_offset(offset);
    }
    let out = area.show_rows(ui, CELL.y, n.div_ceil(per_row), |ui, lines| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        for line in lines {
            ui.horizontal(|ui| {
                for row in line * per_row..((line + 1) * per_row).min(n) {
                    let (rect, resp) = ui.allocate_exact_size(CELL, Sense::click_and_drag());
                    let t = app.tab();
                    let e = &t.entries[t.view[row]];
                    let selected = t.selected.contains(&e.name);
                    let card = rect.shrink(3.0);
                    if selected || resp.hovered() {
                        ui.painter().rect_filled(card, CornerRadius::same(8), if selected { p.select } else { p.hover });
                    }
                    let art = Rect::from_center_size(pos2(rect.center().x, rect.top() + 46.0), vec2(72.0, 72.0));
                    let color = name_color(app, e, &t.path);
                    let name = e.name.clone();
                    let (dir, ext, modified, path) = (e.dir, e.ext().to_string(), e.modified, t.path.join(&e.name));
                    let picture = if !dir && media::is_picture(&ext) { app.media.thumbnail(&path, modified).map(|t| (t.id(), t.size_vec2())) } else { None };
                    match picture {
                        Some((id, size)) => {
                            let fit = size * (art.width() / size.x.max(size.y)).min(1.0);
                            ui.painter().image(id, Rect::from_center_size(art.center(), fit), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
                        }
                        None if dir => icons::paint(ui.painter(), Icon::Folder, art, p.dim),
                        None => icons::file(ui.painter(), art.shrink(8.0), &ext, p.dim),
                    }
                    let mut job = egui::text::LayoutJob::simple(name, FontId::proportional(12.5), color, CELL.x - 14.0);
                    job.wrap.max_rows = 2;
                    job.wrap.break_anywhere = true;
                    job.halign = Align::Center;
                    let galley = ui.painter().layout_job(job);
                    ui.painter().galley(pos2(rect.center().x, rect.top() + 88.0), galley, color);
                    item_input(app, ui, resp, rect, row);
                }
            });
        }
    });
    blank_space(app, ui, &out);
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(&key), out.state.clamped_offset().y));
}

fn preview(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let decimal = app.config.lang.decimal();
    ui.label(RichText::new(app.text(T::Preview)).strong());
    ui.add_space(8.0);
    let t = app.tab();
    let chosen: Vec<&fs::Entry> = t.view.iter().map(|&i| &t.entries[i]).filter(|e| t.selected.contains(&e.name)).collect();
    if chosen.len() != 1 {
        let bytes: u64 = chosen.iter().filter(|e| !e.dir).map(|e| e.size).sum();
        let text = if chosen.is_empty() { app.text(T::PickFile).to_string() } else { format!("{} {} · {}", chosen.len(), app.text(T::Selected), fs::size(bytes, decimal)) };
        ui.label(RichText::new(text).color(p.dim));
        return;
    }
    let e = chosen[0];
    let (name, dir, bytes, modified, path) = (e.name.clone(), e.dir, e.size, e.modified, t.path.join(&e.name));
    let labels = [app.text(T::Size), app.text(T::Modified), app.text(T::Folder), app.text(T::File)];
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let mut facts = Vec::new();
        match app.media.preview(&path, modified) {
            Some(Content::Picture(texture, [w, h])) => {
                let size = texture.size_vec2();
                let fit = size * (ui.available_width() / size.x).min(1.0);
                ui.image((texture.id(), fit));
                facts.push(format!("{w} × {h}"));
            }
            Some(Content::Text(text)) => {
                Frame::new().fill(p.bg).inner_margin(Margin::same(8)).corner_radius(CornerRadius::same(6)).show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(text).monospace().size(11.0)).wrap());
                });
            }
            Some(Content::Folder(dirs, files)) => facts.push(format!("{}: {dirs} · {}: {files}", labels[2], labels[3])),
            Some(Content::Nothing) => {}
            None => {
                ui.spinner();
            }
        }
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(name).strong()).wrap());
        if !dir {
            facts.push(format!("{}: {}", labels[0], fs::size(bytes, decimal)));
        }
        facts.push(format!("{}: {}", labels[1], fs::date(modified)));
        for fact in facts {
            ui.label(RichText::new(fact).color(p.dim));
        }
    });
}

fn list(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let decimal = app.config.lang.decimal();
    ui.spacing_mut().item_spacing.y = 0.0;
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let widths = app.config.columns;
    let [name_x, size_x, kind_x, modified_x] = columns(head, widths);
    // the left edge of a column drags it wider or narrower
    for (k, x) in [(0, size_x), (1, kind_x), (2, modified_x)] {
        if k == 1 && kind_x == modified_x {
            continue;
        }
        let grip = Rect::from_min_max(pos2(x - 4.0, head.top()), pos2(x + 4.0, head.bottom()));
        let drag = ui.interact(grip, ui.scope_id().with(("grip", k)), Sense::drag()).on_hover_and_drag_cursor(egui::CursorIcon::ResizeHorizontal);
        ui.painter().vline(x, head.y_range().shrink(7.0), Stroke::new(1.0, p.line));
        if drag.dragged() {
            app.config.columns[k] = (f32::from(app.config.columns[k]) - drag.drag_delta().x).clamp(50.0, 400.0) as u16;
        }
    }
    for (by, label, from, to) in [(SortBy::Name, T::Name, name_x, size_x), (SortBy::Size, T::Size, size_x, kind_x), (SortBy::Type, T::Type, kind_x, modified_x), (SortBy::Modified, T::Modified, modified_x, head.right())] {
        if to - from < 1.0 {
            continue;
        }
        let r = Rect::from_min_max(pos2(from, head.top()), pos2(to, head.bottom()));
        let resp = ui.interact(r, ui.scope_id().with(("head", label as usize)), Sense::click());
        let on = app.config.sort == by;
        let color = if resp.hovered() { p.text } else { p.dim };
        let drawn = ui.painter().text(pos2(from + 8.0, r.center().y), Align2::LEFT_CENTER, app.text(label), FontId::proportional(12.5), color);
        if on {
            // drawn, not a character: not every font has the arrow
            let (x, y, d) = (drawn.right() + 10.0, r.center().y, if app.config.ascending { 3.0 } else { -3.0 });
            ui.painter().add(egui::Shape::convex_polygon(vec![pos2(x - 4.0, y + d / 2.0), pos2(x, y - d), pos2(x + 4.0, y + d / 2.0)], p.accent, Stroke::NONE));
        }
        if resp.clicked() {
            app.config.ascending = !on || !app.config.ascending;
            app.config.sort = by;
            app.acts.push(Act::Resort);
        }
    }
    ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, p.line));
    ui.add_space(3.0);

    if nothing_to_show(app, ui) {
        return;
    }
    let n = app.tab().view.len();
    let scroll_to = app.tab_mut().scroll_to.take();
    let mut area = egui::ScrollArea::vertical().auto_shrink(false).id_salt(("list", app.active));
    let key = format!("offset-{}", app.active);
    if let Some(offset) = scroll_to.and_then(|row| scroll_for(ui, &key, row as f32 * ROW, ROW)) {
        area = area.vertical_scroll_offset(offset);
    }
    // only the rows on screen are built, so a folder of any size draws as fast as a small one
    let out = area.show_rows(ui, ROW, n, |ui, range| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for row in range {
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click_and_drag());
            let t = app.tab();
            let e = &t.entries[t.view[row]];
            let selected = t.selected.contains(&e.name);
            let fill = if selected { Some(p.select) } else if resp.hovered() { Some(p.hover) } else if row % 2 == 1 { Some(p.stripe) } else { None };
            if let Some(f) = fill {
                ui.painter().rect_filled(rect, CornerRadius::same(7), f);
            }
            if t.cursor == row && selected {
                ui.painter().rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.0, p.accent), StrokeKind::Inside);
            }
            let [name_x, size_x, kind_x, modified_x] = columns(rect, app.config.columns);
            let color = name_color(app, e, &t.path);
            let y = rect.center().y;
            let art = Rect::from_center_size(pos2(name_x + 18.0, y), vec2(18.0, 18.0));
            if e.dir {
                icons::paint(ui.painter(), Icon::Folder, art, p.dim);
            } else {
                icons::file(ui.painter(), art, e.ext(), p.dim);
            }
            let name_room = Rect::from_min_max(rect.min, pos2(size_x - 8.0, rect.bottom()));
            if t.results.is_some() {
                let path = std::path::Path::new(&e.name);
                let name = folder_name(path);
                let drawn = ui.painter().with_clip_rect(name_room.intersect(ui.clip_rect())).text(pos2(name_x + 34.0, y), Align2::LEFT_CENTER, name, FontId::proportional(13.5), color);
                let parent = path.parent().map_or_else(String::new, |p| p.display().to_string());
                text(ui, name_room, pos2(drawn.right() + 10.0, y), Align2::LEFT_CENTER, &parent, 11.5, p.dim);
            } else {
                text(ui, name_room, pos2(name_x + 34.0, y), Align2::LEFT_CENTER, &e.name, 13.5, color);
            }
            if e.cloud != 0 {
                let mark = Rect::from_center_size(pos2(size_x - 14.0, y), vec2(14.0, 14.0));
                if e.cloud == 1 {
                    icons::paint(ui.painter(), Icon::Cloud, mark, p.accent);
                } else {
                    ui.painter().circle_filled(mark.center(), 4.0, p.accent);
                }
            }
            let bytes = if e.dir { app.sizes.get(&t.path.join(&e.name)).copied() } else { Some(e.size) };
            if let Some(bytes) = bytes {
                text(ui, rect, pos2(kind_x - 10.0, y), Align2::RIGHT_CENTER, &fs::size(bytes, decimal), 12.5, p.dim);
            }
            if modified_x - kind_x > 1.0 {
                let kind = if e.dir { app.text(T::Folder).to_string() } else if e.ext().is_empty() { app.text(T::File).to_string() } else { e.ext().to_uppercase() };
                let room = Rect::from_min_max(pos2(kind_x, rect.top()), pos2(modified_x - 6.0, rect.bottom()));
                text(ui, room, pos2(kind_x + 8.0, y), Align2::LEFT_CENTER, &kind, 12.5, p.dim);
            }
            text(ui, rect, pos2(modified_x + 8.0, y), Align2::LEFT_CENTER, &fs::date(e.modified), 12.5, p.dim);
            item_input(app, ui, resp, rect, row);
        }
    });
    blank_space(app, ui, &out);
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(&key), out.state.clamped_offset().y));
}

fn menu_item(app: &mut App, ui: &mut Ui, label: T, act: Act) {
    if ui.button(app.text(label)).clicked() {
        app.acts.push(act);
        ui.close();
    }
}

fn row_menu(app: &mut App, ui: &mut Ui, row: usize, dir: Option<PathBuf>) {
    ui.set_min_width(190.0);
    menu_item(app, ui, T::Open, Act::Activate(row));
    if let Some(d) = dir {
        menu_item(app, ui, T::OpenTab, Act::NewTab(d.clone()));
        menu_item(app, ui, T::AddFavorite, Act::Favorite(d));
    }
    ui.separator();
    let path = app.tab().path.join(&app.tab().entries[app.tab().view[row]].name);
    if crate::archive::split(&path).is_some() {
        menu_item(app, ui, T::Extract, Act::Extract);
        ui.separator();
    }
    menu_item(app, ui, T::Compress, Act::Compress);
    menu_item(app, ui, T::Cut, Act::Cut);
    menu_item(app, ui, T::Copy, Act::Copy);
    menu_item(app, ui, T::CopyPath, Act::CopyPath);
    ui.separator();
    menu_item(app, ui, T::Rename, Act::Rename);
    menu_item(app, ui, T::Delete, Act::Trash);
    // both need a real file or folder, not a name inside an archive
    if path.exists() {
        ui.separator();
        if path.is_file() {
            menu_item(app, ui, T::VirusTotal, Act::VirusTotal(path));
        }
        if cfg!(windows) {
            menu_item(app, ui, T::WindowsMenu, Act::ShellMenu);
        }
    }
}

fn background_menu(app: &mut App, ui: &mut Ui) {
    ui.set_min_width(190.0);
    menu_item(app, ui, T::NewFolder, Act::NewFolder);
    menu_item(app, ui, T::Paste, Act::Paste);
    if app.can_undo() {
        menu_item(app, ui, T::Undo, Act::Undo);
    }
    menu_item(app, ui, T::SelectAll, Act::SelectAll);
    menu_item(app, ui, T::FolderSizes, Act::FolderSizes);
    menu_item(app, ui, T::AddFavorite, Act::Favorite(app.tab().path.clone()));
    menu_item(app, ui, T::Refresh, Act::Refresh);
}

fn dialog(app: &mut App, ctx: &egui::Context) {
    let Some(mut open) = app.dialog.take() else { return };
    let (mut confirm, mut cancel) = (false, false);
    let mut password = None;
    let lang = app.config.lang;
    let error = app.dialog_error;
    let (yes, no) = match open {
        Dialog::Closing => (T::StopAndClose, T::KeepGoing),
        _ => (T::Ok, T::Cancel),
    };
    let modal = egui::Modal::new(egui::Id::unique("dialog")).show(ctx, |ui| {
        ui.set_width(340.0);
        // a file keeps its extension when its name is typed over, as in Explorer
        let file = matches!(&open, Dialog::Rename(from, _) if !from.is_dir());
        match &mut open {
            Dialog::Closing => {
                ui.label(T::CloseBusy.get(lang));
            }
            Dialog::NewFolder(name) | Dialog::Rename(_, name) => {
                let dot = name.rfind('.').filter(|&dot| file && dot > 0).unwrap_or(name.len());
                let chosen = name[..dot].chars().count();
                let id = egui::Id::unique("name-field");
                let out = egui::TextEdit::singleline(name).id(id).desired_width(f32::INFINITY).show(ui);
                let field = out.response;
                if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    confirm = true;
                } else if !field.has_focus() {
                    field.request_focus();
                    let mut state = out.state;
                    state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(chosen))));
                    state.store(ui.ctx(), id);
                }
            }
            Dialog::Compress(name, _, seven) => {
                ui.label(RichText::new(T::Compress.get(lang)).strong());
                ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY));
                ui.horizontal(|ui| {
                    ui.radio_value(seven, false, "ZIP");
                    ui.radio_value(seven, true, "7z");
                });
                confirm |= ui.input(|i| i.key_pressed(egui::Key::Enter));
            }
            Dialog::Password(typed, ..) => {
                ui.label(RichText::new(T::Password.get(lang)).strong());
                let field = ui.add(egui::TextEdit::singleline(typed).password(true).desired_width(f32::INFINITY));
                if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    confirm = true;
                } else if !field.has_focus() {
                    field.request_focus();
                }
                password = Some(typed.clone());
            }
            Dialog::Trash(paths) => {
                ui.label(RichText::new(T::Delete.get(lang)).strong());
                ui.add_space(4.0);
                for p in paths.iter().take(6) {
                    ui.add(egui::Label::new(folder_name(p)).truncate());
                }
                if paths.len() > 6 {
                    ui.label(format!("+{}", paths.len() - 6));
                }
                confirm |= ui.input(|i| i.key_pressed(egui::Key::Enter));
            }
        }
        if let Some(e) = error {
            ui.colored_label(ui.visuals().error_fg_color, e.get(lang));
        }
        ui.add_space(8.0);
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            cancel |= ui.button(no.get(lang)).clicked();
            confirm |= ui.button(yes.get(lang)).clicked();
        });
    });
    if cancel || modal.should_close() {
        app.dialog_error = None;
        return;
    }
    if !confirm {
        app.dialog = Some(open);
        return;
    }
    app.dialog_error = None;
    let folder = app.tab().path.clone();
    let result: Result<(), Option<T>> = match &open {
        Dialog::Closing => {
            app.stop_and_close();
            Ok(())
        }
        Dialog::Trash(paths) => {
            app.start_job(ops::Job::Trash(paths.clone()), ctx);
            Ok(())
        }
        Dialog::Password(_, what, into) => {
            app.unpack(what.clone(), into.clone(), password.unwrap_or_default(), ctx);
            Ok(())
        }
        Dialog::Compress(name, ..) if !ops::valid_name(name) => Err(Some(T::BadName)),
        Dialog::Compress(name, sources, seven) => {
            let target = ops::free_name(&folder, &format!("{name}.{}", if *seven { "7z" } else { "zip" }), false);
            app.start_job(ops::Job::Compress(sources.clone(), target), ctx);
            Ok(())
        }
        Dialog::NewFolder(name) if !ops::valid_name(name) => Err(Some(T::BadName)),
        Dialog::Rename(_, name) if !ops::valid_name(name) => Err(Some(T::BadName)),
        Dialog::NewFolder(name) => std::fs::create_dir(folder.join(name)).map_err(|e| {
            (e.kind() == std::io::ErrorKind::AlreadyExists).then_some(T::NameTaken).or_else(|| {
                app.message = Some(e.to_string());
                None
            })
        }),
        Dialog::Rename(from, name) => ops::relocate(from, &from.with_file_name(name)).map_err(|e| {
            (e.kind() == std::io::ErrorKind::AlreadyExists).then_some(T::NameTaken).or_else(|| {
                app.message = Some(e.to_string());
                None
            })
        }),
    };
    match result {
        Err(Some(problem)) => {
            app.dialog_error = Some(problem);
            app.dialog = Some(open);
        }
        outcome => {
            let done = outcome.is_ok();
            match open {
                Dialog::NewFolder(name) => {
                    if done {
                        app.remember(crate::history::Undo::Created(folder.join(&name)));
                    }
                    app.tab_mut().selected = [name].into();
                    app.acts.push(Act::Refresh);
                }
                Dialog::Rename(from, name) => {
                    let to = from.with_file_name(&name);
                    if done && from != to {
                        app.tab_mut().renamed(&from, &to);
                        app.remember(crate::history::Undo::Moved(vec![(from, to)]));
                    }
                    app.acts.push(Act::Refresh);
                }
                _ => {}
            }
        }
    }
}

/// A theme as a miniature window; `other` splits it for "follow the system".
fn theme_card(ui: &mut Ui, name: &str, look: theme::Palette, other: Option<theme::Palette>, on: bool, accent: egui::Color32) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(88.0, 78.0), Sense::click());
    let art = Rect::from_min_size(rect.min + vec2(2.0, 2.0), vec2(84.0, 54.0));
    let paint = |painter: &egui::Painter, c: theme::Palette| {
        let part = |x: f32, y: f32, w: f32, h: f32, color| {
            painter.rect_filled(Rect::from_min_size(art.min + vec2(x, y), vec2(w, h)), CornerRadius::same(3), color);
        };
        part(0.0, 0.0, 84.0, 54.0, c.bg);
        part(0.0, 0.0, 84.0, 12.0, c.bar);
        part(0.0, 12.0, 24.0, 42.0, c.side);
        for y in [19.0, 27.0, 35.0] {
            part(5.0, y, 14.0, 3.0, c.dim);
        }
        part(28.0, 25.0, 52.0, 9.0, c.select);
        for (y, w) in [(18.0, 34.0), (28.0, 40.0), (39.0, 28.0)] {
            part(32.0, y, w, 3.0, c.text);
        }
        part(62.0, 44.0, 18.0, 6.0, c.accent);
    };
    paint(ui.painter(), look);
    if let Some(o) = other {
        paint(&ui.painter().with_clip_rect(art.with_min_x(art.center().x)), o);
    }
    let border = if on { Stroke::new(2.0, accent) } else { Stroke::new(1.0, ui.visuals().window_stroke.color) };
    ui.painter().rect_stroke(art, CornerRadius::same(5), border, StrokeKind::Outside);
    ui.painter().text(pos2(rect.center().x, rect.bottom() - 9.0), Align2::CENTER_CENTER, name, FontId::proportional(12.0), ui.visuals().text_color());
    resp.clicked()
}

fn settings(app: &mut App, ctx: &egui::Context) {
    if !app.settings_open {
        return;
    }
    let width = 690.0_f32.min(ctx.content_rect().width() - 80.0);
    let frame = Frame::popup(&ctx.global_style()).inner_margin(Margin::same(20));
    let modal = egui::Modal::new(egui::Id::unique("settings")).frame(frame).show(ctx, |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing = vec2(9.0, 9.0);
        ui.heading(app.text(T::Settings));
        ui.label(RichText::new(app.text(T::Theme)).strong());
        let accent = app.palette.accent;
        ui.horizontal_wrapped(|ui| {
            if theme_card(ui, app.text(T::System), theme::THEMES[0].1, Some(theme::THEMES[1].1), app.config.theme == 0, accent) {
                app.config.theme = 0;
            }
            for (k, (name, look)) in theme::THEMES.iter().enumerate() {
                let label = match k {
                    0 => app.text(T::Light),
                    1 => app.text(T::Dark),
                    _ => name,
                };
                if theme_card(ui, label, *look, None, app.config.theme == k + 1, accent) {
                    app.config.theme = k + 1;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(app.text(T::Transparency));
            ui.add(egui::Slider::new(&mut app.config.transparency, 0..=60).suffix("%"));
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(app.text(T::Language));
            egui::ComboBox::from_id_salt("language").width(190.0).selected_text(app.config.lang.name()).show_ui(ui, |ui| {
                for lang in Lang::ALL {
                    ui.selectable_value(&mut app.config.lang, lang, lang.name());
                }
            });
        });
        let label = app.text(T::ShowHidden);
        if ui.checkbox(&mut app.config.hidden, label).changed() {
            app.acts.push(Act::Resort);
        }
        let label = app.text(T::StartAtLogin);
        let mut on = app.at_login;
        if ui.checkbox(&mut on, label).changed() {
            match extras::set_start_at_login(on) {
                Ok(()) => app.at_login = on,
                Err(e) => app.message = Some(e.to_string()),
            }
        }
        if cfg!(windows) {
            let label = app.text(T::KeepInTray);
            ui.checkbox(&mut app.config.tray, label);
        }
        ui.separator();
        ui.label(RichText::new(format!("Racko {} · {}", env!("CARGO_PKG_VERSION"), app.text(T::About))).size(12.0).color(app.palette.dim));
        ui.hyperlink_to("github.com/VICKYFIRNANSYAH/Racko", "https://github.com/VICKYFIRNANSYAH/Racko");
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| ui.button(app.text(T::Close)).clicked()).inner
    });
    if modal.inner || modal.should_close() {
        app.settings_open = false;
    }
}

fn map(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let decimal = app.config.lang.decimal();
    let Some(m) = &app.map else { return };
    let total: u64 = m.children.iter().map(|c| c.bytes).sum();
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{}  ·  {}", folder_name(&m.root), fs::size(total, decimal))).strong());
        if m.busy {
            ui.spinner();
        }
    });
    let area = ui.available_rect_before_wrap().shrink2(vec2(0.0, 6.0));
    // tiles past these would be too small to see
    let shown = &m.children[..m.children.len().min(200)];
    let sizes: Vec<u64> = shown.iter().map(|c| c.bytes).collect();
    let mut go = None;
    for (i, (child, rect)) in shown.iter().zip(crate::treemap::layout(&sizes, area)).enumerate() {
        if rect.width() < 2.0 || rect.height() < 2.0 {
            continue;
        }
        let tile = rect.shrink(1.0);
        let resp = ui.interact(tile, ui.scope_id().with(("tile", i)), Sense::click());
        let hue = (i as f32 * 0.137) % 1.0;
        let fill: egui::Color32 = egui::epaint::Hsva::new(hue, 0.45, if p.dark { 0.35 } else { 0.85 }, 1.0).into();
        ui.painter().rect_filled(tile, CornerRadius::same(5), if resp.hovered() { fill.gamma_multiply(1.2) } else { fill });
        let name = folder_name(&child.path);
        if tile.width() > 60.0 && tile.height() > 34.0 {
            text(ui, tile.shrink(4.0), tile.min + vec2(7.0, 12.0), Align2::LEFT_CENTER, &name, 12.5, p.text);
            text(ui, tile.shrink(4.0), tile.min + vec2(7.0, 27.0), Align2::LEFT_CENTER, &fs::size(child.bytes, decimal), 11.0, p.text);
        }
        if resp.on_hover_text(format!("{name}  ·  {}", fs::size(child.bytes, decimal))).clicked() && child.dir {
            go = Some(child.path.clone());
        }
    }
    if let Some(path) = go {
        app.acts.push(Act::MapInto(path));
    }
}

fn tools(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let decimal = app.config.lang.decimal();
    ui.add_space(10.0);
    if ui.button(app.text(T::DiskMap)).clicked() {
        app.acts.push(Act::Map);
    }
    ui.add_space(10.0);
    ui.label(RichText::new(app.text(T::Cleaner)).size(18.0).strong());
    ui.label(RichText::new(app.text(T::CleanerAbout)).color(p.dim));
    ui.add_space(6.0);
    ui.label(app.tab().path.display().to_string());
    ui.horizontal(|ui| {
        if ui.add_enabled(!app.cleaner.scanning(), egui::Button::new(app.text(T::Scan))).clicked() {
            app.acts.push(Act::Scan);
        }
        if app.cleaner.scanning() {
            ui.spinner();
        }
    });
    if app.cleaner.scanned && app.cleaner.found.is_empty() {
        ui.label(app.text(T::NothingFound));
    }
    if app.cleaner.found.is_empty() {
        return;
    }
    let chosen: Vec<PathBuf> = app.cleaner.found.iter().filter(|f| f.1).map(|f| f.0.path.clone()).collect();
    let bytes: u64 = app.cleaner.found.iter().filter(|f| f.1).map(|f| f.0.bytes).sum();
    ui.horizontal(|ui| {
        if ui.button(app.text(T::SelectAll)).clicked() {
            app.cleaner.found.iter_mut().for_each(|f| f.1 = true);
        }
        let label = format!("{} ({}, {})", app.text(T::Delete), chosen.len(), fs::size(bytes, decimal));
        if ui.add_enabled(!chosen.is_empty() && !app.busy(), egui::Button::new(label)).clicked() {
            app.dialog = Some(Dialog::Trash(chosen.clone()));
        }
    });
    let root = app.cleaner.root.clone();
    let count = app.cleaner.found.len();
    egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, 22.0, count, |ui, range| {
        for (junk, ticked) in &mut app.cleaner.found[range] {
            let name = junk.path.strip_prefix(&root).unwrap_or(&junk.path).display().to_string();
            ui.checkbox(ticked, format!("{name}  —  {}", fs::size(junk.bytes, decimal)));
        }
    });
}
