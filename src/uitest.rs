// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! The window driven as a person would: clicks on what is on screen, drags and keys, then a look
//! at the files on disk. No real window is opened, and neither the clipboard nor the settings of
//! whoever runs the tests are touched.

use super::*;
use egui::{pos2, vec2, Event, Pos2, Rect};
use std::fs;

const COMMAND: Modifiers = Modifiers::COMMAND;

/// Big enough to be caught half way, small enough for many tests at once.
const BIG: u64 = 64;

/// A folder of its own for one test, removed at the end.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Scratch {
        Scratch::under(std::env::temp_dir(), tag)
    }

    fn under(base: PathBuf, tag: &str) -> Scratch {
        let dir = base.join(format!("racko-ui-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn at(&self, name: &str) -> PathBuf {
        name.split('/').fold(self.0.clone(), |p, part| p.join(part))
    }

    fn file(&self, name: &str, text: &str) -> PathBuf {
        let path = self.at(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    fn dir(&self, name: &str) -> PathBuf {
        let path = self.at(name);
        fs::create_dir_all(&path).unwrap();
        path
    }

    /// A file that takes a while to copy.
    fn big(&self, name: &str, mib: u64) -> PathBuf {
        let path = self.at(name);
        fs::File::create(&path).unwrap().set_len(mib * 1024 * 1024).unwrap();
        path
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.at(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    }

    fn has(&self, name: &str) -> bool {
        self.at(name).exists()
    }

    fn names(&self, dir: &str) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.at(dir)).unwrap().map(|i| i.unwrap().file_name().to_string_lossy().into_owned()).collect();
        // Finder leaves this in a folder it moved something to the Trash from
        names.retain(|n| n != ".DS_Store");
        names.sort();
        names
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        fs::read(&self.0).map_err(|e| e.to_string())
    }
}

struct Window {
    ctx: egui::Context,
    app: App,
    time: f64,
    modifiers: Modifiers,
    /// every text of the last frame and where it was drawn
    texts: Vec<(String, Rect)>,
    commands: Vec<egui::ViewportCommand>,
}

fn collect(shape: &egui::Shape, clip: Rect, out: &mut Vec<(String, Rect)>) {
    match shape {
        egui::Shape::Vec(many) => many.iter().for_each(|s| collect(s, clip, out)),
        egui::Shape::Text(t) => {
            let rect = t.galley.rect.translate(t.pos.to_vec2()).intersect(clip);
            if rect.is_positive() {
                out.push((t.galley.text().to_string(), rect));
            }
        }
        _ => {}
    }
}

impl Window {
    fn open(folder: &Path) -> Window {
        let ctx = egui::Context::default();
        let app = App::create(&ctx, Args { folder: Some(folder.to_path_buf()), ..Args::default() });
        let mut window = Window { ctx, app, time: 0.0, modifiers: Modifiers::NONE, texts: Vec::new(), commands: Vec::new() };
        window.settle();
        window
    }

    fn input(&mut self, mut events: Vec<Event>) -> egui::RawInput {
        self.time += 0.03;
        events.insert(0, Event::ModifiersChanged(self.modifiers));
        egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1180.0, 720.0))), time: Some(self.time), events, focused: true, ..Default::default() }
    }

    fn pass(&mut self, input: egui::RawInput) {
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            app.step(&ctx);
            app.frame(ui);
        });
        // nothing is painted, so there are no pictures to upload
        out.textures_delta.clear();
        self.texts.clear();
        for clipped in &out.shapes {
            collect(&clipped.shape, clipped.clip_rect, &mut self.texts);
        }
        for view in out.viewport_output.values() {
            self.commands.extend(view.commands.iter().cloned());
        }
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = self.input(events);
        self.pass(input);
    }

    /// Frames until the background work is done and drawn.
    fn settle(&mut self) {
        let start = Instant::now();
        loop {
            self.frame(Vec::new());
            let idle = !self.app.busy() && self.app.tabs.iter().all(|t| !t.loading() && !t.searching) && self.app.hashing.is_none() && self.app.sizes_in.is_none() && !self.app.cleaner.scanning();
            if idle {
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(30), "still busy");
            std::thread::sleep(Duration::from_millis(5));
        }
        for _ in 0..3 {
            self.frame(Vec::new());
        }
    }

    /// Frames for a while, for things that are timed.
    fn wait(&mut self, millis: u64) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(millis) {
            self.frame(Vec::new());
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn shown(&self, text: &str) -> bool {
        self.texts.iter().any(|t| t.0 == text)
    }

    fn has_text(&self, part: &str) -> bool {
        self.texts.iter().any(|t| t.0.contains(part))
    }

    /// Where `text` was drawn last, which is what lies on top.
    fn find(&self, text: &str) -> Pos2 {
        let found = self.texts.iter().rev().find(|t| t.0 == text);
        found.unwrap_or_else(|| panic!("{text:?} is not on screen: {:?}", self.texts.iter().map(|t| &t.0).collect::<Vec<_>>())).1.center()
    }

    /// Like `find`, for a row of the file list: the sidebar and the tabs hold names too.
    fn row(&self, name: &str) -> Pos2 {
        let found = self.texts.iter().find(|t| t.0 == name && t.1.left() > 200.0 && t.1.top() > 100.0);
        found.unwrap_or_else(|| panic!("no row {name:?}: {:?}", self.texts.iter().map(|t| &t.0).collect::<Vec<_>>())).1.center()
    }

    fn button(&mut self, at: Pos2, button: egui::PointerButton, pressed: bool) {
        self.frame(vec![Event::PointerButton { pos: at, button, pressed, modifiers: self.modifiers }]);
    }

    fn move_to(&mut self, at: Pos2) {
        self.frame(vec![Event::PointerMoved(at)]);
    }

    fn click_at(&mut self, at: Pos2) {
        // apart in time from the click before, so that the two are not a double click
        self.time += 1.0;
        self.move_to(at);
        self.button(at, egui::PointerButton::Primary, true);
        self.button(at, egui::PointerButton::Primary, false);
        self.frame(Vec::new());
    }

    fn click(&mut self, text: &str) {
        let at = self.find(text);
        self.click_at(at);
    }

    fn click_row(&mut self, name: &str) {
        let at = self.row(name);
        self.click_at(at);
    }

    fn double_click(&mut self, name: &str) {
        let at = self.row(name);
        self.time += 1.0;
        self.move_to(at);
        for _ in 0..2 {
            self.button(at, egui::PointerButton::Primary, true);
            self.button(at, egui::PointerButton::Primary, false);
        }
        self.settle();
    }

    fn right_click_at(&mut self, at: Pos2) {
        self.time += 1.0;
        self.move_to(at);
        self.button(at, egui::PointerButton::Secondary, true);
        self.button(at, egui::PointerButton::Secondary, false);
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    /// Opens the menu of a row and picks from it.
    fn menu(&mut self, name: &str, item: &str) {
        let at = self.row(name);
        self.right_click_at(at);
        self.click(item);
        self.frame(Vec::new());
    }

    /// The menu of the empty space under the list.
    fn background(&mut self, item: &str) {
        self.right_click_at(pos2(600.0, 560.0));
        self.click(item);
        self.frame(Vec::new());
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.time += 1.0;
        self.move_to(from);
        self.button(from, egui::PointerButton::Primary, true);
        for step in 1..=6 {
            self.move_to(from.lerp(to, step as f32 / 6.0));
        }
        self.button(to, egui::PointerButton::Primary, false);
        self.settle();
    }

    fn key(&mut self, modifiers: Modifiers, key: Key) {
        self.modifiers = modifiers;
        for pressed in [true, false] {
            self.frame(vec![Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }]);
        }
        self.modifiers = Modifiers::NONE;
        self.frame(Vec::new());
    }

    fn typed(&mut self, text: &str) {
        self.frame(vec![Event::Text(text.to_string())]);
    }

    /// Replaces what is in the focused text box.
    fn retype(&mut self, text: &str) {
        self.key(COMMAND, Key::A);
        self.typed(text);
    }

    fn copy(&mut self) {
        self.frame(vec![Event::Copy]);
        self.settle();
    }

    fn cut(&mut self) {
        self.frame(vec![Event::Cut]);
        self.settle();
    }

    /// Ctrl+V as it arrives: only the release of V.
    fn press_paste(&mut self, modifiers: Modifiers) {
        self.modifiers = modifiers;
        self.frame(vec![Event::Key { key: Key::V, physical_key: None, pressed: false, repeat: false, modifiers }]);
        self.modifiers = Modifiers::NONE;
    }

    fn paste(&mut self) {
        self.press_paste(COMMAND);
        self.settle();
    }

    fn go(&mut self, folder: &Path) {
        self.app.acts.push(Act::Go(folder.to_path_buf()));
        self.settle();
    }

    fn close_requested(&mut self) {
        self.commands.clear();
        let mut input = self.input(Vec::new());
        input.viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
        self.pass(input);
        self.frame(Vec::new());
    }

    fn told_to_close(&self) -> bool {
        self.commands.iter().any(|c| matches!(c, egui::ViewportCommand::Close))
    }

    fn refused_to_close(&self) -> bool {
        self.commands.iter().any(|c| matches!(c, egui::ViewportCommand::CancelClose))
    }

    fn names(&self) -> Vec<String> {
        let t = self.app.tab();
        t.view.iter().map(|&i| t.entries[i].name.clone()).collect()
    }
}

#[test]
fn moving_about() {
    let s = Scratch::new("move-about");
    s.file("outer/inner/deep.txt", "1");
    s.file("top.txt", "1");
    let mut w = Window::open(&s.0);
    assert_eq!(w.names(), ["outer", "top.txt"]);
    w.double_click("outer");
    assert_eq!(w.app.tab().path, s.at("outer"));
    w.double_click("inner");
    assert_eq!(w.names(), ["deep.txt"]);
    w.key(Modifiers::NONE, Key::Backspace);
    w.settle();
    assert_eq!(w.app.tab().path, s.at("outer"));
    w.key(Modifiers::ALT, Key::ArrowLeft);
    w.settle();
    assert_eq!(w.app.tab().path, s.at("outer/inner"));
    w.key(Modifiers::ALT, Key::ArrowRight);
    w.settle();
    assert_eq!(w.app.tab().path, s.at("outer"));
    // the address box
    w.key(COMMAND, Key::L);
    w.frame(Vec::new());
    w.retype(&s.0.display().to_string());
    w.key(Modifiers::NONE, Key::Enter);
    w.settle();
    assert_eq!(w.app.tab().path, s.0);
    // a file is handed to the system
    w.double_click("top.txt");
    assert_eq!(w.app.opened, [s.at("top.txt")]);
}

#[test]
fn copy_and_paste_never_replace() {
    let s = Scratch::new("copy-paste");
    s.file("from/note.txt", "new");
    s.file("from/folder/in.txt", "inside");
    s.file("to/note.txt", "old");
    let mut w = Window::open(&s.at("from"));
    w.click_row("note.txt");
    let at = w.row("folder");
    w.modifiers = COMMAND;
    w.click_at(at);
    w.modifiers = Modifiers::NONE;
    w.copy();
    w.go(&s.at("to"));
    w.paste();
    assert_eq!(s.names("to"), ["folder", "note (2).txt", "note.txt"]);
    assert_eq!((s.read("to/note.txt"), s.read("to/note (2).txt"), s.read("to/folder/in.txt")), ("old".into(), "new".into(), "inside".into()));
    assert_eq!(s.names("from"), ["folder", "note.txt"]);
    // Ctrl let go before V still pastes
    w.press_paste(Modifiers::NONE);
    w.settle();
    assert_eq!(s.names("to"), ["folder", "folder (2)", "note (2).txt", "note (3).txt", "note.txt"]);
    // taken back: only what the paste made goes away
    w.key(COMMAND, Key::Z);
    w.settle();
    assert_eq!(s.names("to"), ["folder", "note (2).txt", "note.txt"]);
}

#[test]
fn typing_v_is_not_a_paste() {
    let s = Scratch::new("typing-v");
    s.file("a.txt", "1");
    let mut w = Window::open(&s.0);
    w.click_row("a.txt");
    w.copy();
    w.key(Modifiers::NONE, Key::V);
    w.settle();
    assert_eq!(s.names(""), ["a.txt"]);
}

#[test]
fn cut_paste_and_undo() {
    let s = Scratch::new("cut");
    s.file("from/a.txt", "A");
    s.dir("to");
    let mut w = Window::open(&s.at("from"));
    w.click_row("a.txt");
    w.cut();
    w.go(&s.at("to"));
    w.paste();
    assert!(!s.has("from/a.txt"));
    assert_eq!(s.read("to/a.txt"), "A");
    w.key(COMMAND, Key::Z);
    w.settle();
    assert_eq!(s.read("from/a.txt"), "A");
    assert!(!s.has("to/a.txt"));
}

#[test]
fn renaming() {
    let s = Scratch::new("rename");
    s.file("a.txt", "A");
    s.file("b.txt", "B");
    let mut w = Window::open(&s.0);
    w.click_row("a.txt");
    w.key(Modifiers::NONE, Key::F2);
    w.frame(Vec::new());
    // onto a name that is taken: said so, and both stay
    w.retype("b.txt");
    w.key(Modifiers::NONE, Key::Enter);
    assert!(w.shown("That name already exists."));
    assert_eq!((s.read("a.txt"), s.read("b.txt")), ("A".into(), "B".into()));
    w.frame(Vec::new());
    w.retype("x/y");
    w.click("OK");
    assert!(w.shown("That name can't be used."));
    w.click("Cancel");
    // the name is selected without its extension: typing replaces just that
    w.key(Modifiers::NONE, Key::F2);
    w.frame(Vec::new());
    w.frame(Vec::new());
    w.typed("c");
    w.click("OK");
    w.settle();
    assert_eq!(s.names(""), ["b.txt", "c.txt"]);
    w.key(COMMAND, Key::Z);
    w.settle();
    assert_eq!(s.names(""), ["a.txt", "b.txt"]);
}

#[test]
fn a_new_folder_and_back() {
    let s = Scratch::new("new-folder");
    let mut w = Window::open(&s.0);
    w.key(COMMAND | Modifiers::SHIFT, Key::N);
    w.frame(Vec::new());
    w.click("OK");
    w.settle();
    assert_eq!(s.names(""), ["New folder"]);
    w.background("New folder");
    w.frame(Vec::new());
    w.click("OK");
    w.settle();
    assert_eq!(s.names(""), ["New folder", "New folder (2)"]);
    w.background("Undo");
    w.settle();
    assert_eq!(s.names(""), ["New folder"]);
}

#[test]
fn delete_asks_and_can_be_undone() {
    let s = Scratch::new("delete");
    s.file("keep.txt", "k");
    s.file("gone.txt", "precious");
    let mut w = Window::open(&s.0);
    w.click_row("gone.txt");
    w.key(Modifiers::NONE, Key::Delete);
    w.click("Cancel");
    w.settle();
    assert!(s.has("gone.txt"));
    w.key(Modifiers::NONE, Key::Delete);
    w.click("OK");
    w.settle();
    assert_eq!(s.names(""), ["keep.txt"], "{:?}", w.app.message);
    // on macOS things come back through Finder
    if !cfg!(target_os = "macos") {
        w.key(COMMAND, Key::Z);
        w.settle();
        assert_eq!(s.read("gone.txt"), "precious", "{:?}", w.app.message);
    }
}

#[test]
fn dragging_on_one_drive_moves_and_ctrl_copies() {
    let s = Scratch::new("drag");
    s.file("a.txt", "A");
    s.file("b.txt", "B");
    s.dir("into");
    let mut w = Window::open(&s.0);
    let (from, to) = (w.row("a.txt"), w.row("into"));
    w.drag(from, to);
    assert!(!s.has("a.txt"));
    assert_eq!(s.read("into/a.txt"), "A");
    w.modifiers = COMMAND;
    let (from, to) = (w.row("b.txt"), w.row("into"));
    w.drag(from, to);
    w.modifiers = Modifiers::NONE;
    assert_eq!((s.read("b.txt"), s.read("into/b.txt")), ("B".into(), "B".into()));
    // dropped on itself: nothing happens
    let at = w.row("into");
    w.drag(at, at + vec2(40.0, 0.0));
    assert_eq!(s.names(""), ["b.txt", "into"]);
}

#[test]
fn files_dropped_from_outside_are_copied() {
    let s = Scratch::new("outside");
    let file = s.file("elsewhere/x.txt", "X");
    s.dir("here");
    let mut w = Window::open(&s.at("here"));
    let mut input = w.input(Vec::new());
    input.dropped_files.push(std::sync::Arc::new(Dropped(file)));
    w.pass(input);
    w.settle();
    assert_eq!((s.read("here/x.txt"), s.read("elsewhere/x.txt")), ("X".into(), "X".into()));
}

/// A second drive to test with, where there is one.
fn other_drive(tag: &str) -> Option<Scratch> {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    (base.is_dir() && !ops::same_volume(&base, &std::env::temp_dir())).then(|| Scratch::under(base, tag))
}

#[test]
fn dragging_to_another_drive_copies() {
    let Some(far) = other_drive("far-drag") else { return };
    let s = Scratch::new("near-drag");
    s.file("a.txt", "A");
    let mut w = Window::open(&s.0);
    w.app.acts.push(Act::Favorite(far.0.clone()));
    w.settle();
    let (from, to) = (w.row("a.txt"), w.find(&folder_name(&far.0)));
    w.drag(from, to);
    assert_eq!((s.read("a.txt"), far.read("a.txt")), ("A".into(), "A".into()));
    // with Shift it is a move
    s.file("b.txt", "B");
    w.settle();
    w.wait(600);
    w.modifiers = Modifiers::SHIFT;
    let (from, to) = (w.row("b.txt"), w.find(&folder_name(&far.0)));
    w.drag(from, to);
    w.modifiers = Modifiers::NONE;
    assert!(!s.has("b.txt"));
    assert_eq!(far.read("b.txt"), "B");
}

#[test]
fn moving_to_another_drive_keeps_the_contents() {
    let Some(far) = other_drive("far-move") else { return };
    let s = Scratch::new("near-move");
    s.file("folder/a.txt", "A");
    s.file("folder/deep/b.txt", "B");
    let mut w = Window::open(&s.0);
    w.click_row("folder");
    w.cut();
    w.go(&far.0);
    w.paste();
    assert!(!s.has("folder"), "{:?}", w.app.message);
    assert_eq!((far.read("folder/a.txt"), far.read("folder/deep/b.txt")), ("A".into(), "B".into()));
    w.key(COMMAND, Key::Z);
    w.settle();
    assert_eq!((s.read("folder/a.txt"), s.read("folder/deep/b.txt")), ("A".into(), "B".into()));
    assert!(!far.has("folder"));
}

/// Starts pasting a big file into "to" and pauses it on the card.
fn paused_copy(s: &Scratch) -> Window {
    s.dir("to");
    s.big("big.bin", BIG);
    let mut w = Window::open(&s.0);
    w.click_row("big.bin");
    w.copy();
    w.go(&s.at("to"));
    w.press_paste(COMMAND);
    // held half way: once some of it is through
    let progress = w.app.jobs.first().expect("copying").run.progress.clone();
    let start = Instant::now();
    while progress.bytes.load(Ordering::Relaxed) == 0 {
        assert!(start.elapsed() < Duration::from_secs(10), "the copy did not start");
        std::thread::yield_now();
    }
    progress.pause.store(true, Ordering::Relaxed);
    w.wait(400);
    w
}

#[test]
fn a_copy_shows_how_far_it_is_and_can_be_paused_and_cancelled() {
    let s = Scratch::new("card");
    let mut w = paused_copy(&s);
    assert!(w.shown("Copying → to"), "{:?}", w.texts);
    assert!(w.shown("big.bin") && w.has_text("Paused") && w.has_text("/ 64"), "{:?}", w.texts);
    assert!(w.shown("Resume") && w.shown("Cancel"));
    // no file of that name until the copy is whole, only one that says it is a part
    assert!(!s.has("to/big.bin"));
    assert!(s.names("to").iter().all(|n| n.starts_with(".racko-part-")), "{:?}", s.names("to"));
    w.click("Cancel");
    w.settle();
    assert_eq!(s.names("to"), Vec::<String>::new(), "{:?}", w.app.message);
    assert_eq!(fs::metadata(s.at("big.bin")).unwrap().len(), BIG * 1024 * 1024);
}

#[test]
fn a_paused_copy_resumes_to_a_whole_file() {
    let s = Scratch::new("resume");
    let mut w = paused_copy(&s);
    w.click("Resume");
    w.settle();
    assert_eq!(s.names("to"), ["big.bin"]);
    assert_eq!(fs::metadata(s.at("to/big.bin")).unwrap().len(), BIG * 1024 * 1024);
}

#[test]
fn closing_during_a_copy_asks_first() {
    let s = Scratch::new("closing");
    let mut w = paused_copy(&s);
    w.close_requested();
    assert!(w.refused_to_close() && !w.told_to_close());
    assert!(w.shown("Stop and close"), "{:?}", w.texts);
    w.click("Keep going");
    assert!(w.app.busy() && w.app.dialog.is_none() && !w.told_to_close());
    w.close_requested();
    w.click("Stop and close");
    w.settle();
    assert!(w.told_to_close());
    assert_eq!(s.names("to"), Vec::<String>::new());
    // with nothing running the window just closes
    w.close_requested();
    assert!(!w.refused_to_close());
}

/// Waits for something another thread does.
fn until(w: &mut Window, what: &str, done: impl Fn(&Window) -> bool) {
    let start = Instant::now();
    while !done(w) {
        assert!(start.elapsed() < Duration::from_secs(10), "never happened: {what}; {:?}", w.app.message);
        w.wait(20);
    }
}

#[test]
fn other_work_runs_beside_a_copy_and_what_would_clash_waits() {
    let s = Scratch::new("beside");
    let mut w = paused_copy(&s);
    s.file("small.txt", "s");
    s.file("to/gone.txt", "g");
    s.dir("elsewhere");
    // another copy, into the same folder, does not wait for the paused one
    w.app.acts.push(Act::Go(s.0.clone()));
    w.frame(Vec::new());
    until(&mut w, "the list", |w| w.has_text("small.txt"));
    w.click_row("small.txt");
    w.frame(vec![Event::Copy]);
    w.frame(Vec::new());
    w.app.acts.push(Act::Go(s.at("to")));
    w.frame(Vec::new());
    w.press_paste(COMMAND);
    until(&mut w, "the second copy", |_| s.has("to/small.txt"));
    // nor does deleting something else
    until(&mut w, "the list", |w| w.has_text("gone.txt"));
    w.click_row("gone.txt");
    w.key(Modifiers::NONE, Key::Delete);
    w.click("OK");
    // and the job itself over, which on macOS is a moment after the file has left
    until(&mut w, "the delete", |w| !s.has("to/gone.txt") && w.app.jobs.len() == 1);
    // moving away what is being copied does wait
    w.app.acts.push(Act::Go(s.0.clone()));
    w.wait(100);
    until(&mut w, "the list", |w| w.has_text("big.bin") && w.has_text("small.txt"));
    w.click_row("big.bin");
    w.frame(vec![Event::Cut]);
    w.frame(Vec::new());
    w.app.acts.push(Act::Go(s.at("elsewhere")));
    w.frame(Vec::new());
    w.press_paste(COMMAND);
    w.wait(400);
    assert_eq!((w.app.jobs.len(), w.app.queue.len()), (1, 1));
    assert!(w.has_text("+1 waiting"), "{:?}", w.texts);
    assert!(s.has("big.bin") && !s.has("elsewhere/big.bin"));
    w.key(COMMAND, Key::Z);
    assert!(w.shown("Wait until the current task is done."));
    w.click("Resume");
    w.settle();
    assert_eq!(s.names("to"), ["big.bin", "small.txt"], "{:?}", w.app.message);
    assert!(!s.has("big.bin"));
    assert_eq!(fs::metadata(s.at("elsewhere/big.bin")).unwrap().len(), BIG * 1024 * 1024);
}

#[test]
fn two_copies_into_one_folder_get_two_names() {
    let s = Scratch::new("twins");
    let mut w = paused_copy(&s);
    // the same file once more, while the first is half way
    w.press_paste(COMMAND);
    w.wait(100);
    until(&mut w, "both running", |w| w.app.jobs.len() == 2 || s.has("to/big (2).bin"));
    w.click("Resume");
    w.settle();
    assert_eq!(s.names("to"), ["big (2).bin", "big.bin"], "{:?}", w.app.message);
}

#[test]
fn packing_browsing_and_unpacking() {
    for seven in [false, true] {
        let ext = if seven { "7z" } else { "zip" };
        let s = Scratch::new(&format!("pack-{ext}"));
        s.file("stuff/one.txt", "1");
        s.file("stuff/sub/two.txt", "22");
        s.dir("out");
        let mut w = Window::open(&s.0);
        w.menu("stuff", "Compress…");
        if seven {
            w.click("7z");
        }
        w.click("OK");
        w.settle();
        let archive = format!("stuff.{ext}");
        assert!(s.has(&archive), "{:?}", w.app.message);
        assert_eq!(s.names(""), ["out", "stuff", archive.as_str()]);
        // browsed like a folder
        w.double_click(&archive);
        assert_eq!(w.names(), ["stuff"]);
        w.double_click("stuff");
        assert_eq!(w.names(), ["sub", "one.txt"]);
        // nothing inside can be changed
        w.click_row("one.txt");
        w.key(Modifiers::NONE, Key::Delete);
        assert!(w.app.dialog.is_none() && w.shown("Archives can't be changed: extract first."));
        // copied out
        w.click_row("one.txt");
        w.copy();
        w.go(&s.at("out"));
        w.paste();
        assert_eq!(s.read("out/one.txt"), "1", "{:?}", w.app.message);
        // unpacked whole, next to the archive
        w.go(&s.0);
        w.menu(&archive, "Extract");
        w.settle();
        assert_eq!(s.read("stuff (2)/stuff/sub/two.txt"), "22", "{:?}", w.app.message);
    }
}

#[test]
fn a_locked_archive_asks_for_its_password() {
    use std::io::Write;
    let s = Scratch::new("password");
    let mut zip = zip::ZipWriter::new(fs::File::create(s.at("locked.zip")).unwrap());
    zip.start_file("secret.txt", zip::write::SimpleFileOptions::default().with_aes_encryption(zip::AesMode::Aes256, "open sesame")).unwrap();
    zip.write_all(b"treasure").unwrap();
    zip.finish().unwrap();
    let mut w = Window::open(&s.0);
    w.menu("locked.zip", "Extract");
    w.settle();
    assert!(w.shown("Archive password"), "{:?}", w.app.message);
    w.typed("open sesame");
    w.key(Modifiers::NONE, Key::Enter);
    w.settle();
    assert_eq!(s.read("locked/secret.txt"), "treasure", "{:?}", w.app.message);
}

#[test]
fn searching() {
    let s = Scratch::new("search");
    s.file("report.pdf", "1");
    s.file("photo.jpg", "1");
    s.file("deep/er/report-old.pdf", "1");
    let mut w = Window::open(&s.0);
    // typing narrows the folder
    w.click("Search this folder");
    w.typed("report");
    w.frame(Vec::new());
    assert_eq!(w.names(), ["report.pdf"]);
    // Enter goes into the folders below
    w.key(Modifiers::NONE, Key::Enter);
    w.settle();
    assert_eq!(w.names().len(), 2, "{:?}", w.names());
    assert!(w.shown("report-old.pdf"));
    w.key(Modifiers::NONE, Key::Escape);
    w.settle();
    assert!(w.app.tab().results.is_none());
    assert_eq!(w.names(), ["deep", "photo.jpg", "report.pdf"]);
    // by pattern
    w.click_at(pos2(980.0, 67.0));
    w.retype("*.pdf;*.jpg");
    w.key(Modifiers::NONE, Key::Enter);
    w.settle();
    assert_eq!(w.names().len(), 3, "{:?}", w.names());
}

#[test]
fn sorting_hidden_grid_and_selection() {
    let s = Scratch::new("view");
    s.file("a.txt", "333");
    s.file("b.txt", "1");
    s.file("c.txt", "22");
    s.file(".secret", "1");
    let mut w = Window::open(&s.0);
    w.click("Size");
    w.frame(Vec::new());
    assert_eq!(w.names().iter().filter(|n| !n.starts_with('.')).collect::<Vec<_>>(), ["b.txt", "c.txt", "a.txt"]);
    w.click("Name");
    w.frame(Vec::new());
    if !cfg!(windows) {
        // a dot hides a file everywhere but on Windows, which goes by its own mark
        assert_eq!(w.names(), ["a.txt", "b.txt", "c.txt"]);
        w.key(COMMAND, Key::H);
        assert_eq!(w.names().len(), 4);
    }
    w.click_row("a.txt");
    w.modifiers = Modifiers::SHIFT;
    w.click_row("c.txt");
    w.modifiers = Modifiers::NONE;
    assert_eq!(w.app.tab().selected.len(), 3);
    w.key(COMMAND, Key::A);
    assert_eq!(w.app.tab().selected.len(), w.names().len());
    w.key(Modifiers::NONE, Key::Escape);
    assert!(w.app.tab().selected.is_empty());
    w.key(Modifiers::NONE, Key::End);
    w.key(Modifiers::NONE, Key::ArrowUp);
    assert!(w.app.tab().selected.contains("b.txt"));
    w.app.config.grid = true;
    w.settle();
    assert!(w.shown("a.txt") && !w.shown("Size"));
}

#[test]
fn tabs_split_favorites_and_the_tree() {
    let s = Scratch::new("tabs");
    s.file("left/a.txt", "A");
    s.dir("right/child");
    let mut w = Window::open(&s.at("left"));
    let tabs = w.app.tabs.len();
    w.key(COMMAND, Key::T);
    w.settle();
    assert_eq!(w.app.tabs.len(), tabs + 1);
    w.go(&s.at("right"));
    w.key(COMMAND, Key::W);
    w.settle();
    assert_eq!(w.app.tabs.len(), tabs);
    // a pinned tab stays
    w.app.acts.push(Act::TogglePin(w.app.active));
    w.settle();
    w.key(COMMAND, Key::W);
    w.settle();
    assert_eq!(w.app.tabs.len(), tabs);
    // split: copy in one pane, paste in the other
    w.key(Modifiers::NONE, Key::F3);
    w.settle();
    assert!(w.app.split.is_some());
    w.go(&s.at("right"));
    let left = w.app.tabs.iter().position(|t| t.path == s.at("left")).unwrap_or_else(|| {
        let other = w.app.split.unwrap();
        w.app.acts.push(Act::SwitchTab(other));
        w.settle();
        w.go(&s.at("left"));
        w.app.active
    });
    if w.app.active != left {
        w.click_row("a.txt");
        w.settle();
    }
    assert_eq!(w.app.active, left);
    w.click_row("a.txt");
    w.copy();
    let child = w.row("child");
    w.click_at(child);
    assert_eq!(w.app.tab().path, s.at("right"), "a press makes the pane active");
    w.paste();
    assert_eq!(s.read("right/a.txt"), "A");
    w.key(Modifiers::NONE, Key::F3);
    w.settle();
    assert!(w.app.split.is_none());
    // favorites, from a row's menu
    w.go(&s.at("right"));
    w.menu("child", "Add to favorites");
    w.settle();
    assert_eq!(w.app.config.favorites, [s.at("right/child")]);
    w.go(&s.0);
    let at = w.find("child");
    w.click_at(at);
    w.settle();
    assert_eq!(w.app.tab().path, s.at("right/child"));
    // the tree reads a folder when it is opened
    w.app.acts.push(Act::Expand(s.0.clone()));
    w.settle();
    w.wait(200);
    assert_eq!(w.app.tree.get(&s.0).cloned().flatten(), Some(vec![s.at("left"), s.at("right")]));
}

#[test]
fn sizes_map_preview_cleaner_and_fingerprint() {
    let s = Scratch::new("tools");
    s.file("app/package.json", "{}");
    s.file("app/node_modules/dep/index.js", "12345678");
    s.file("app/src.js", "keep me");
    s.file("readme.txt", "the preview shows this line");
    let mut w = Window::open(&s.0);
    w.background("Calculate folder sizes");
    w.settle();
    assert_eq!(w.app.sizes.get(&s.at("app")), Some(&17), "{:?}", w.app.sizes);
    w.key(Modifiers::ALT, Key::P);
    w.click_row("readme.txt");
    w.wait(500);
    assert!(w.shown("the preview shows this line"), "{:?}", w.texts);
    w.key(Modifiers::ALT, Key::P);
    w.app.acts.push(Act::Map);
    w.wait(500);
    assert!(w.app.map.is_some() && w.shown("app"), "{:?}", w.texts);
    w.key(Modifiers::NONE, Key::Escape);
    assert!(w.app.map.is_none());
    w.app.tools_open = true;
    w.settle();
    w.click("Scan this folder");
    w.settle();
    assert_eq!(w.app.cleaner.found.len(), 1);
    w.click("Select all");
    w.settle();
    w.click("Move to Recycle Bin (1, 8 B)");
    w.click("OK");
    w.settle();
    assert!(!s.has("app/node_modules") && s.has("app/src.js"), "{:?}", w.app.message);
    assert!(w.app.cleaner.found.is_empty());
    w.key(Modifiers::NONE, Key::Escape);
    w.menu("readme.txt", "Check on VirusTotal");
    w.settle();
    let address = w.app.opened.pop().expect("a web page").display().to_string();
    assert!(address.starts_with("https://www.virustotal.com/gui/file/") && address.len() == 36 + 64, "{address}");
}

#[test]
fn settings_change_the_window_at_once() {
    let s = Scratch::new("settings");
    let mut w = Window::open(&s.0);
    // the gear, at the far end of the toolbar
    w.click_at(pos2(1155.0, 58.0));
    w.settle();
    assert!(w.app.settings_open, "{:?}", w.texts);
    w.click("Dark");
    assert_eq!(w.app.config.theme, 2);
    w.click("English");
    w.frame(Vec::new());
    w.click("Bahasa Indonesia");
    w.settle();
    assert_eq!(w.app.config.lang, crate::i18n::Lang::Id);
    w.click("Tampilkan file tersembunyi");
    assert!(w.app.config.hidden);
    w.click("Tutup");
    w.settle();
    assert!(!w.app.settings_open);
    assert!(w.shown("Folder ini kosong."));
}

#[test]
fn a_folder_changed_by_another_program_is_read_again() {
    let s = Scratch::new("watch");
    let mut w = Window::open(&s.0);
    s.file("new.txt", "1");
    w.wait(1500);
    assert_eq!(w.names(), ["new.txt"]);
}

#[test]
fn a_folder_that_cannot_be_read_says_why() {
    let s = Scratch::new("unreadable");
    s.dir("there");
    let mut w = Window::open(&s.at("there"));
    fs::remove_dir(s.at("there")).unwrap();
    w.key(Modifiers::NONE, Key::F5);
    w.settle();
    assert!(w.app.tab().error.is_some());
    w.key(Modifiers::NONE, Key::Backspace);
    w.settle();
    assert!(w.app.tab().error.is_none() && w.app.tab().path == s.0);
}

#[test]
fn the_address_bar_goes_up_by_a_click_and_takes_a_typed_path() {
    let s = Scratch::new("crumbs");
    s.dir("inner");
    let mut w = Window::open(&s.at("inner"));
    w.click(&crate::app::folder_name(&s.0));
    w.settle();
    assert_eq!(w.app.tab().path, s.0);
    // at the top of the drive there is one name, and the rest of the bar is free
    let top = s.0.ancestors().last().expect("a root").to_path_buf();
    w.go(&top);
    w.click_at(pos2(600.0, 64.0));
    w.frame(Vec::new());
    assert_eq!(w.app.address, Some(top.display().to_string()), "{:?}", w.texts);
}

#[test]
fn the_tools_open_the_disk_map_and_tick_what_the_cleaner_found() {
    let s = Scratch::new("tools-page");
    s.file("app/package.json", "{}");
    s.file("app/node_modules/dep/index.js", "12345678");
    let mut w = Window::open(&s.0);
    w.app.tools_open = true;
    w.settle();
    w.click("Open");
    w.wait(300);
    assert!(w.app.map.is_some() && !w.app.tools_open);
    // back to the tools with the map still under them, and ask for it again
    w.app.tools_open = true;
    w.settle();
    w.click("Open");
    w.wait(300);
    assert!(w.app.map.is_some() && !w.app.tools_open);
    w.click("Close");
    w.settle();
    assert!(w.app.map.is_none());
    w.app.tools_open = true;
    w.settle();
    w.click("Scan this folder");
    w.settle();
    let ticked = |w: &Window| w.app.cleaner.found.iter().filter(|f| f.1).count();
    w.click("Select all");
    w.settle();
    assert_eq!(ticked(&w), 1);
    w.click("Select all");
    w.settle();
    assert_eq!(ticked(&w), 0);
    // a click on the row ticks it, and the question names the project
    let name = std::path::Path::new("app").join("node_modules");
    w.click(&name.display().to_string());
    w.settle();
    assert_eq!(ticked(&w), 1);
    w.click("Move to Recycle Bin (1, 8 B)");
    w.settle();
    assert!(w.shown(&name.display().to_string()), "{:?}", w.texts);
    w.click("Cancel");
    w.settle();
    assert!(s.has("app/node_modules"));
}

/// Needs a phone plugged in, unlocked and set to file transfer: `cargo test phone -- --ignored`.
/// Only reads from it: opens it from the sidebar and pastes one file into a folder here.
#[test]
#[ignore]
#[cfg(windows)]
fn a_phone_opens_from_the_sidebar_and_gives_a_copy() {
    let s = Scratch::new("phone");
    s.dir("here");
    let device = crate::device::names().into_iter().next().expect("a phone");
    let root = Path::new(crate::device::ROOT).join(&device);
    let storage = crate::device::list(&root).unwrap().first().expect("storage: unlock the phone").name.clone();
    let file = crate::device::list(&root.join(&storage)).unwrap().into_iter().filter(|e| !e.dir && !e.hidden && e.size > 0).min_by_key(|e| e.size).expect("a file");
    let mut w = Window::open(&s.0);
    until(&mut w, "the phone in the sidebar", |w| w.has_text(&device));
    w.click(&device);
    until(&mut w, "its storage", |w| w.names().contains(&storage));
    w.app.acts.push(Act::Go(root.join(&storage)));
    until(&mut w, "the files", |w| w.names().contains(&file.name));
    // nothing on it can be removed or renamed
    w.app.tab_mut().selected.insert(file.name.clone());
    w.key(Modifiers::NONE, Key::Delete);
    w.wait(100);
    assert!(w.app.dialog.is_none() && w.app.message.as_deref() == Some(w.app.text(T::DeviceReadOnly)), "{:?}", w.app.message);
    w.frame(vec![Event::Copy]);
    w.frame(Vec::new());
    w.settle();
    w.app.acts.push(Act::Go(s.at("here")));
    w.frame(Vec::new());
    w.press_paste(COMMAND);
    w.settle();
    assert_eq!(fs::metadata(s.at("here").join(&file.name)).map(|m| m.len()).ok(), Some(file.size), "{:?}", w.app.message);
}
