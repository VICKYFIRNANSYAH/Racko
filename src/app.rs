// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! The window's state and what can be done to it. Drawing is in `ui`.

use crate::device;
use crate::config::Config;
use crate::fs::{self, Entry};
use crate::i18n::T;
use crate::history::Undo;
use crate::{archive, clean, extras, media, ops, search, theme, treemap, watch, Args};
use eframe::egui::{self, Key, Modifiers};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct Tab {
    pub path: PathBuf,
    back: Vec<PathBuf>,
    forward: Vec<PathBuf>,
    pub entries: Vec<Entry>,
    /// indexes into `entries`, as shown
    pub view: Vec<usize>,
    pub search: String,
    pub selected: HashSet<String>,
    /// position in `view` of the row last clicked or reached by the arrows
    pub cursor: usize,
    anchor: usize,
    pub error: Option<String>,
    loading: Option<Receiver<std::io::Result<Vec<Entry>>>>,
    /// a row to scroll to on the next frame
    pub scroll_to: Option<usize>,
    /// set while the tab shows search results instead of a folder
    pub results: Option<search::Search>,
    pub searching: bool,
}

impl Tab {
    fn new(path: PathBuf) -> Tab {
        Tab { path, back: Vec::new(), forward: Vec::new(), entries: Vec::new(), view: Vec::new(), search: String::new(), selected: HashSet::new(), cursor: 0, anchor: 0, error: None, loading: None, scroll_to: None, results: None, searching: false }
    }

    pub fn loading(&self) -> bool {
        self.loading.is_some()
    }

    pub fn can_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub fn can_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    pub fn title(&self) -> String {
        folder_name(&self.path)
    }

    /// Keeps a renamed item selected. A search result also has to take its new path, as it is
    /// not read from disk again.
    pub fn renamed(&mut self, from: &Path, to: &Path) {
        if self.results.is_none() {
            self.selected = [folder_name(to)].into();
            return;
        }
        let new = to.to_string_lossy().into_owned();
        if let Some(e) = self.entries.iter_mut().find(|e| Path::new(&e.name) == from) {
            e.name = new.clone();
            e.key = folder_name(to).to_lowercase();
        }
        self.selected = [new].into();
    }

    /// Drops search results that are not on disk any more.
    fn forget_missing(&mut self) {
        self.entries.retain(|e| std::fs::symlink_metadata(&e.name).is_ok());
        let names: HashSet<&str> = self.entries.iter().map(|e| e.name.as_str()).collect();
        self.selected.retain(|n| names.contains(n.as_str()));
    }
}

pub fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

pub struct Drive {
    pub mount: PathBuf,
    pub label: String,
    pub free: u64,
    pub total: u64,
}

pub struct Clip {
    pub paths: Vec<PathBuf>,
    pub cut: bool,
}

pub enum Dialog {
    NewFolder(String),
    /// the item with its full path (search results lie in other folders), new name
    Rename(PathBuf, String),
    Trash(Vec<PathBuf>),
    /// asked before the window closes on unfinished work
    Closing,
    /// name of the new archive, what goes in, "7z" instead of zip
    Compress(String, Vec<PathBuf>, bool),
    /// password, what to unpack, into
    Password(String, Vec<(PathBuf, String)>, PathBuf),
}

/// The running job as the progress card shows it.
pub struct Meter {
    /// what is being done, and where to
    pub what: T,
    pub place: Option<String>,
    pub started: Instant,
    /// bytes a second, smoothed
    pub speed: f64,
    seen: (Instant, u64),
}

impl Meter {
    fn new(job: &ops::Job) -> Meter {
        let (what, place) = match job {
            ops::Job::Copy(_, into) => (T::Copying, Some(folder_name(into))),
            ops::Job::Move(_, into) => (T::Moving, Some(folder_name(into))),
            ops::Job::Trash(_) => (T::Deleting, None),
            ops::Job::Undo(_) => (T::Undoing, None),
            ops::Job::Extract(_, into, _) => (T::Extracting, Some(folder_name(into))),
            ops::Job::TakeOut(..) => (T::Extracting, None),
            ops::Job::Compress(_, target) => (T::Compressing, Some(folder_name(target))),
        };
        let now = Instant::now();
        Meter { what, place, started: now, speed: 0.0, seen: (now, 0) }
    }

    pub fn measure(&mut self, bytes: u64, paused: bool) {
        let now = Instant::now();
        let seconds = now.duration_since(self.seen.0).as_secs_f64();
        if paused {
            self.seen = (now, bytes);
            self.speed = 0.0;
        } else if seconds >= 0.5 {
            let fresh = bytes.saturating_sub(self.seen.1) as f64 / seconds;
            self.speed = if self.speed == 0.0 { fresh } else { self.speed * 0.7 + fresh * 0.3 };
            self.seen = (now, bytes);
        }
    }
}

// tests keep what is copied to themselves, and leave the clipboard of whoever runs them alone
thread_local!(static TEST_CLIPBOARD: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) });

fn clipboard_put(paths: &[PathBuf]) -> Result<(), String> {
    if cfg!(test) {
        TEST_CLIPBOARD.with(|c| *c.borrow_mut() = paths.to_vec());
        return Ok(());
    }
    arboard::Clipboard::new().and_then(|mut c| c.set().file_list(paths)).map_err(|e| e.to_string())
}

fn clipboard_files() -> Vec<PathBuf> {
    if cfg!(test) {
        return TEST_CLIPBOARD.with(|c| c.borrow().clone());
    }
    arboard::Clipboard::new().and_then(|mut c| c.get().file_list()).unwrap_or_default()
}

/// A job on its way.
pub struct Working {
    pub run: ops::Running,
    pub meter: Meter,
    uses: ops::Uses,
}

/// More than this at once only slows the disk down.
const AT_ONCE: usize = 4;

#[derive(Default)]
pub struct Cleaner {
    pub root: PathBuf,
    pub found: Vec<(clean::Junk, bool)>,
    scanning: Option<Receiver<Vec<clean::Junk>>>,
    cancel: Arc<AtomicBool>,
    pub scanned: bool,
}

impl Cleaner {
    pub fn scanning(&self) -> bool {
        self.scanning.is_some()
    }

    /// Gives up a scan half way.
    pub fn stop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.scanning = None;
    }
}

/// What a click or key asks for; done after the frame is drawn.
pub enum Act {
    Go(PathBuf),
    /// into a folder of the disk map, which stays open
    MapInto(PathBuf),
    Back,
    Forward,
    Up,
    Refresh,
    NewTab(PathBuf),
    CloseTab(usize),
    SwitchTab(usize),
    Activate(usize),
    Click(usize, Modifiers),
    Cut,
    Copy,
    Paste,
    Rename,
    Trash,
    NewFolder,
    CopyPath,
    SelectAll,
    Undo,
    ToggleSplit,
    Favorite(PathBuf),
    Unfavorite(PathBuf),
    TogglePin(usize),
    /// open or close a folder of the tree in the sidebar
    Expand(PathBuf),
    OpenBin,
    /// look the file up on virustotal.com by its fingerprint
    VirusTotal(PathBuf),
    /// Explorer's own menu (Windows)
    ShellMenu,
    FolderSizes,
    /// every drive instead of the folder's subfolders
    Search(bool),
    Extract,
    Compress,
    Map,
    Resort,
    Scan,
}

pub struct App {
    pub config: Config,
    saved: Config,
    pub tabs: Vec<Tab>,
    pub active: usize,
    pub drives: Vec<Drive>,
    drives_in: Option<Receiver<Vec<Drive>>>,
    drives_read: Instant,
    pub places: Vec<(T, crate::icons::Icon, PathBuf)>,
    pub clip: Option<Clip>,
    pub jobs: Vec<Working>,
    /// what waits because it would get in the way of a running job
    pub queue: VecDeque<ops::Job>,
    /// locked archives still to be asked about: what, and into where
    locked: VecDeque<(Vec<(PathBuf, String)>, PathBuf)>,
    /// the window closes as soon as the work has stopped
    pub closing: bool,
    /// a press of V that arrived as a key, so it was not a paste
    v_pressed: bool,
    sized: bool,
    /// what a test would have had another program open
    #[cfg(test)]
    opened: Vec<PathBuf>,
    history: Vec<Undo>,
    watcher: watch::Watcher,
    pub media: media::Media,
    /// how many cells a row of the grid holds, for the arrow keys
    pub per_row: usize,
    /// the other tab on screen in split view
    pub split: Option<usize>,
    /// folders opened in the sidebar, with what is inside once it is read
    pub tree: HashMap<PathBuf, Option<Vec<PathBuf>>>,
    tree_in: (std::sync::mpsc::Sender<(PathBuf, Vec<PathBuf>)>, Receiver<(PathBuf, Vec<PathBuf>)>),
    pub sizes: HashMap<PathBuf, u64>,
    sizes_in: Option<Receiver<(PathBuf, u64)>>,
    pub at_login: bool,
    hashing: Option<Receiver<std::io::Result<String>>>,
    #[cfg(windows)]
    window: Option<crate::win::Window>,
    #[cfg(windows)]
    tray: Option<crate::win::Tray>,
    /// set by "Quit" in the tray: the window then really closes
    #[cfg(windows)]
    quit: Arc<AtomicBool>,
    /// the disk map on screen instead of the list
    pub map: Option<treemap::Map>,
    /// files being dragged inside the window, and the folder under the pointer
    pub dragging: Vec<PathBuf>,
    pub drop_on: Option<PathBuf>,
    pub message: Option<String>,
    pub dialog: Option<Dialog>,
    pub dialog_error: Option<T>,
    pub settings_open: bool,
    pub tools_open: bool,
    pub cleaner: Cleaner,
    /// text of the address box while it is open
    pub address: Option<String>,
    pub focus_search: bool,
    pub acts: Vec<Act>,
    pub palette: theme::Palette,
    was_focused: bool,
    screenshot: Option<(PathBuf, Instant)>,
    /// taking a picture or being tested: the settings are left as they are
    keep_settings: bool,
}

const DRIVES_EVERY: Duration = Duration::from_secs(3);

fn drives(ctx: egui::Context) -> Receiver<Vec<Drive>> {
    let (tx, rx) = channel();
    // on a thread: a sleeping or network drive can take seconds to answer
    std::thread::spawn(move || {
        // no drive list is not fatal: the sidebar just has none
        let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() else { return };
        let list: &[sysinfo::Disk] = &disks;
        let mut out: Vec<Drive> = list
            .iter()
            .filter(|d| !["/boot", "/snap", "/System", "/private", "/var/lib/docker", "/var/lib/containers", "/run/credentials"].iter().any(|p| d.mount_point().starts_with(p)))
            .map(|d| {
                let mount = d.mount_point().to_path_buf();
                let name = d.name().to_string_lossy();
                let place = mount.display().to_string();
                let label = if name.is_empty() || !cfg!(windows) { place } else { format!("{name} ({})", place.trim_end_matches('\\')) };
                let label = label.trim_end_matches(if cfg!(windows) { '\\' } else { '\0' }).to_string();
                Drive { mount, label, free: d.available_space(), total: d.total_space() }
            })
            .collect();
        out.sort_by(|a, b| a.mount.cmp(&b.mount));
        out.dedup_by(|a, b| a.mount == b.mount);
        // phones and cameras: no drive letter, and no telling how full they are
        out.extend(crate::device::names().into_iter().map(|name| Drive { mount: Path::new(crate::device::ROOT).join(&name), label: name, free: 0, total: 0 }));
        let _ = tx.send(out);
        ctx.request_repaint();
    });
    rx
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, args: Args) -> App {
        #[allow(unused_mut)]
        let mut app = App::create(&cc.egui_ctx, args);
        #[cfg(windows)]
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(RawWindowHandle::Win32(h)) = cc.window_handle().map(|h| h.as_raw()) {
                app.window = Some(crate::win::Window(h.hwnd.get()));
            }
        }
        app
    }

    fn create(ctx: &egui::Context, args: Args) -> App {
        theme::load_font(ctx);
        // tests neither read nor write the settings of whoever runs them
        let saved = if cfg!(test) { Config::default() } else { Config::load() };
        let mut config = if args.screenshot.is_some() { Config::default() } else { saved.clone() };
        config.lang = args.lang.unwrap_or(config.lang);
        config.theme = args.theme.unwrap_or(config.theme);
        config.split |= args.split;
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let mut tabs: Vec<Tab> = config.tabs.iter().filter(|p| p.is_dir()).cloned().map(Tab::new).collect();
        let mut active = config.active.min(tabs.len().saturating_sub(1));
        if let Some(folder) = args.folder.filter(|p| p.is_dir()) {
            tabs.push(Tab::new(folder));
            active = tabs.len() - 1;
        }
        if tabs.is_empty() {
            tabs.push(Tab::new(home.clone()));
        }
        use crate::icons::Icon;
        let places = [
            (T::Home, Icon::Home, Some(home.clone())),
            (T::Desktop, Icon::Screen, dirs::desktop_dir()),
            (T::Downloads, Icon::Download, dirs::download_dir()),
            (T::Documents, Icon::File, dirs::document_dir()),
            (T::Pictures, Icon::Picture, dirs::picture_dir()),
            (T::Music, Icon::Music, dirs::audio_dir()),
            (T::Videos, Icon::Video, dirs::video_dir()),
        ]
        .into_iter()
        .filter_map(|(t, i, p)| p.map(|p| (t, i, p)))
        .collect();
        let mut app = App {
            palette: theme::pick(config.theme, false),
            saved: config.clone(),
            config,
            tabs,
            active,
            drives: Vec::new(),
            drives_in: Some(drives(ctx.clone())),
            drives_read: Instant::now(),
            places,
            clip: None,
            jobs: Vec::new(),
            queue: VecDeque::new(),
            locked: VecDeque::new(),
            closing: false,
            v_pressed: false,
            sized: false,
            #[cfg(test)]
            opened: Vec::new(),
            history: Vec::new(),
            watcher: watch::Watcher::new(ctx.clone()),
            media: media::Media::new(ctx.clone()),
            per_row: 1,
            split: None,
            tree: HashMap::new(),
            tree_in: channel(),
            sizes: HashMap::new(),
            sizes_in: None,
            at_login: extras::starts_at_login(),
            hashing: None,
            #[cfg(windows)]
            window: None,
            #[cfg(windows)]
            tray: None,
            #[cfg(windows)]
            quit: Arc::default(),
            map: None,
            dragging: Vec::new(),
            drop_on: None,
            message: None,
            dialog: None,
            dialog_error: None,
            settings_open: args.settings,
            tools_open: args.tools,
            cleaner: Cleaner::default(),
            address: None,
            focus_search: false,
            acts: Vec::new(),
            was_focused: true,
            keep_settings: cfg!(test) || args.screenshot.is_some(),
            screenshot: args.screenshot.map(|p| (p, Instant::now() + Duration::from_secs(3))),
        };
        ctx.set_zoom_factor(f32::from(app.config.zoom) / 100.0);
        app.config.pinned = app.config.pinned.min(app.tabs.len());
        app.load(app.active, ctx);
        if app.config.split {
            app.open_split(ctx);
        }
        app
    }

    /// Shows a second pane: the next tab, or a new one on the same folder.
    fn open_split(&mut self, ctx: &egui::Context) {
        if self.tabs.len() == 1 {
            self.tabs.push(Tab::new(self.tab().path.clone()));
        }
        let other = (self.active + 1) % self.tabs.len();
        self.split = Some(other);
        self.load(other, ctx);
    }

    /// Puts the tray icon up or takes it down, and turns closing into hiding while it is up.
    #[cfg(windows)]
    fn keep_in_tray(&mut self, ctx: &egui::Context) -> bool {
        let Some(window) = self.window else { return false };
        if !self.config.tray {
            self.tray = None;
            return false;
        }
        if self.tray.is_none() {
            match crate::win::tray(window, self.quit.clone(), ctx.clone(), self.text(T::Open), self.text(T::Quit)) {
                Ok(tray) => self.tray = Some(tray),
                Err(e) => {
                    self.message = Some(e);
                    self.config.tray = false;
                }
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && self.tray.is_some() && !self.quit.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            window.hide();
            return true;
        }
        false
    }

    /// Folder sizes are still being added up.
    pub fn sizes_busy(&self) -> bool {
        self.sizes_in.is_some()
    }

    pub fn busy(&self) -> bool {
        !self.jobs.is_empty() || !self.queue.is_empty()
    }

    /// Closing in the middle of the work would cut a file off: ask first.
    fn guard_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && self.busy() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.dialog = Some(Dialog::Closing);
            self.dialog_error = None;
            self.settings_open = false;
        }
        if self.closing && !self.busy() {
            self.closing = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// Stops everything, then closes.
    pub fn stop_and_close(&mut self) {
        self.queue.clear();
        self.locked.clear();
        for working in &self.jobs {
            working.run.progress.cancel.store(true, Ordering::Relaxed);
        }
        self.closing = true;
    }

    /// A smaller window on a screen that the usual size would not fit.
    fn fit_screen(&mut self, ctx: &egui::Context) {
        if self.sized {
            return;
        }
        let Some(screen) = ctx.input(|i| i.viewport().monitor_size) else { return };
        self.sized = true;
        // room for the task bar or dock
        let most = egui::vec2(screen.x - 40.0, screen.y - 100.0);
        let usual = egui::vec2(1180.0, 720.0);
        if usual.x > most.x || usual.y > most.y {
            let size = usual.min(most);
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            let at = egui::pos2((screen.x - size.x) / 2.0, ((screen.y - 60.0 - size.y) / 2.0).max(0.0));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(at));
        }
    }

    /// Reads again what is on screen.
    fn reload(&mut self, ctx: &egui::Context) {
        self.sizes.clear();
        self.load(self.active, ctx);
        if let Some(other) = self.split {
            self.load(other, ctx);
        }
    }

    pub fn text(&self, t: T) -> &'static str {
        t.get(self.config.lang)
    }

    pub fn tab(&self) -> &Tab {
        &self.tabs[self.active]
    }

    pub fn tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    fn load(&mut self, i: usize, ctx: &egui::Context) {
        // results are not a folder that can be read again, only checked
        if self.tabs[i].results.is_some() {
            self.tabs[i].forget_missing();
            self.resort();
            return;
        }
        let (tx, rx) = channel();
        let (path, ctx) = (self.tabs[i].path.clone(), ctx.clone());
        std::thread::spawn(move || {
            let _ = tx.send(fs::list(&path));
            ctx.request_repaint();
        });
        self.tabs[i].loading = Some(rx);
    }

    pub fn resort(&mut self) {
        let c = &self.config;
        for t in &mut self.tabs {
            let needle = if t.results.is_some() { String::new() } else { t.search.to_lowercase() };
            t.view = fs::view(&t.entries, &needle, c.hidden, c.sort, c.ascending);
            t.cursor = t.cursor.min(t.view.len().saturating_sub(1));
        }
    }

    /// Takes in what the background threads finished.
    fn receive(&mut self, ctx: &egui::Context) {
        let mut changed = false;
        for t in &mut self.tabs {
            let Some(result) = t.loading.as_ref().and_then(|rx| rx.try_recv().ok()) else { continue };
            t.loading = None;
            changed = true;
            match result {
                Ok(entries) => {
                    t.entries = entries;
                    t.error = None;
                }
                Err(e) => {
                    t.entries.clear();
                    t.error = Some(e.to_string());
                }
            }
            let names: HashSet<&str> = t.entries.iter().map(|e| e.name.as_str()).collect();
            t.selected.retain(|n| names.contains(n.as_str()));
        }
        for t in &mut self.tabs {
            let Some(s) = &t.results else { continue };
            loop {
                match s.found.try_recv() {
                    Ok(more) => {
                        changed |= !more.is_empty();
                        t.entries.extend(more);
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        t.searching = false;
                        break;
                    }
                    Err(_) => break,
                }
            }
        }
        if changed {
            self.resort();
        }
        if let Some(m) = &mut self.map {
            m.receive();
        }
        for (folder, inside) in self.tree_in.1.try_iter() {
            if let Some(slot) = self.tree.get_mut(&folder) {
                *slot = Some(inside);
            }
        }
        if let Some(result) = self.hashing.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.hashing = None;
            self.message = None;
            match result {
                Ok(hash) => self.open(format!("https://www.virustotal.com/gui/file/{hash}").into()),
                Err(e) => self.message = Some(e.to_string()),
            }
        }
        if let Some(rx) = &self.sizes_in {
            loop {
                match rx.try_recv() {
                    Ok((folder, bytes)) => {
                        self.sizes.insert(folder, bytes);
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        self.sizes_in = None;
                        break;
                    }
                    Err(_) => break,
                }
            }
        }
        if let Some(d) = self.drives_in.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.drives = d;
            self.drives_in = None;
        }
        let mut reports = Vec::new();
        let mut i = 0;
        while i < self.jobs.len() {
            match self.jobs[i].run.done.try_recv() {
                Ok(report) => {
                    self.jobs.remove(i);
                    reports.push(report);
                }
                Err(_) => i += 1,
            }
        }
        if !reports.is_empty() {
            let mut errors = Vec::new();
            for report in reports {
                errors.extend(report.errors);
                self.history.extend(report.undo);
                // a locked archive asks for its password; only what stayed locked is tried again
                if let Some(into) = report.into.filter(|_| !report.locked.is_empty() && !self.closing) {
                    self.locked.push_back((report.locked, into));
                }
                match report.taken_out {
                    Some((ops::After::Open, paths)) => paths.into_iter().for_each(|p| self.open(p)),
                    Some((ops::After::Clipboard, paths)) => self.set_clipboard(paths, false),
                    None => {}
                }
            }
            // what the cleaner was told to remove leaves its list only once it is really gone
            self.cleaner.found.retain(|f| f.0.path.exists());
            // a job that went well leaves the complaint of another on screen
            if let Some(first) = errors.first() {
                self.message = Some(if errors.len() > 1 { format!("{first} (+{})", errors.len() - 1) } else { first.clone() });
            }
            self.reload(ctx);
            self.drives_in = Some(drives(ctx.clone()));
            self.pump(ctx);
        }
        // one question at a time
        if self.dialog.is_none() {
            if let Some((what, into)) = self.locked.pop_front() {
                self.dialog = Some(Dialog::Password(String::new(), what, into));
            }
        }
        if let Some(found) = self.cleaner.scanning.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.cleaner.scanning = None;
            self.cleaner.scanned = true;
            self.cleaner.found = found.into_iter().map(|j| (j, false)).collect();
        }
    }

    fn go(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.tools_open = false;
        self.address = None;
        self.map = None;
        let t = self.tab_mut();
        if t.results.take().is_some() && t.path == path {
            self.entered(ctx);
            return;
        }
        if t.path == path {
            return;
        }
        t.back.push(std::mem::replace(&mut t.path, path));
        t.forward.clear();
        self.entered(ctx);
    }

    /// The tab's folder changed.
    fn entered(&mut self, ctx: &egui::Context) {
        let i = self.active;
        let t = &mut self.tabs[i];
        t.entries.clear();
        t.view.clear();
        t.selected.clear();
        t.search.clear();
        t.results = None;
        t.searching = false;
        t.cursor = 0;
        t.scroll_to = Some(0);
        self.message = None;
        if self.map.is_some() {
            self.map = Some(treemap::Map::start(self.tabs[i].path.clone(), ctx.clone()));
        }
        self.load(i, ctx);
    }

    pub fn selected_paths(&self) -> Vec<PathBuf> {
        let t = self.tab();
        t.view.iter().map(|&i| &t.entries[i].name).filter(|n| t.selected.contains(*n)).map(|n| t.path.join(n)).collect()
    }

    /// Inside an archive or on a phone nothing can be changed; says so and returns true.
    fn read_only(&mut self) -> bool {
        if device::is(&self.tab().path) {
            self.message = Some(self.text(T::DeviceReadOnly).to_string());
            return true;
        }
        let inside = !self.tab().path.is_dir() && archive::split(&self.tab().path).is_some();
        if inside {
            self.message = Some(self.text(T::ArchiveReadOnly).to_string());
        }
        inside
    }

    fn open(&mut self, path: PathBuf) {
        #[cfg(test)]
        self.opened.push(path.clone());
        if cfg!(test) {
            return;
        }
        if let Err(e) = open::that_detached(path) {
            self.message = Some(e.to_string());
        }
    }

    fn set_clipboard(&mut self, paths: Vec<PathBuf>, cut: bool) {
        if let Err(e) = clipboard_put(&paths) {
            self.message = Some(e);
        }
        self.clip = Some(Clip { paths, cut });
    }

    pub fn unpack(&mut self, what: Vec<(PathBuf, String)>, into: PathBuf, password: String, ctx: &egui::Context) {
        self.start_job(ops::Job::Extract(what, into, password), ctx);
    }

    /// Runs the job now, or once it no longer gets in the way of another.
    pub fn start_job(&mut self, job: ops::Job, ctx: &egui::Context) {
        self.message = None;
        self.queue.push_back(job);
        self.pump(ctx);
    }

    /// Starts every waiting job that may run. One never overtakes another that it clashes with.
    fn pump(&mut self, ctx: &egui::Context) {
        let mut held = Vec::new();
        for job in std::mem::take(&mut self.queue) {
            let uses = job.uses();
            let free = self.jobs.len() < AT_ONCE && !self.jobs.iter().map(|w| &w.uses).chain(&held).any(|other| uses.clashes(other));
            if free {
                let ctx = ctx.clone();
                let meter = Meter::new(&job);
                let run = ops::start(job, move || ctx.request_repaint());
                self.jobs.push(Working { run, meter, uses });
            } else {
                held.push(uses);
                self.queue.push_back(job);
            }
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn remember(&mut self, undo: Undo) {
        self.history.push(undo);
    }

    /// A drag inside the window ended, or files came in from another program.
    fn drops(&mut self, ctx: &egui::Context) {
        if !self.dragging.is_empty() && !ctx.input(|i| i.pointer.any_down()) {
            let paths = std::mem::take(&mut self.dragging);
            if let Some(into) = self.drop_on.take().filter(|d| !paths.contains(d)) {
                // as in Explorer: onto another drive a drag copies, unless Shift says move
                let (ctrl, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
                let copy = ctrl || (!shift && !ops::same_volume(&paths[0], &into));
                self.start_job(if copy { ops::Job::Copy(paths, into) } else { ops::Job::Move(paths, into) }, ctx);
            }
        }
        let incoming: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| p.exists()).collect());
        if !incoming.is_empty() {
            let into = self.tab().path.clone();
            self.start_job(ops::Job::Copy(incoming, into), ctx);
        }
    }

    fn run(&mut self, act: Act, ctx: &egui::Context) {
        match act {
            Act::Go(p) => self.go(p, ctx),
            Act::MapInto(p) => {
                self.go(p, ctx);
                self.map = Some(treemap::Map::start(self.tab().path.clone(), ctx.clone()));
            }
            Act::Back => {
                let t = self.tab_mut();
                if let Some(p) = t.back.pop() {
                    t.forward.push(std::mem::replace(&mut t.path, p));
                    self.entered(ctx);
                }
            }
            Act::Forward => {
                let t = self.tab_mut();
                if let Some(p) = t.forward.pop() {
                    t.back.push(std::mem::replace(&mut t.path, p));
                    self.entered(ctx);
                }
            }
            Act::Up => {
                let above = self.tab().path.parent().filter(|p| !p.as_os_str().is_empty() && p.as_os_str() != device::ROOT);
                if let Some(p) = above.map(Path::to_path_buf) {
                    self.go(p, ctx);
                }
            }
            Act::Refresh => {
                self.reload(ctx);
                self.drives_in = Some(drives(ctx.clone()));
            }
            Act::NewTab(p) => {
                self.tabs.push(Tab::new(p));
                self.active = self.tabs.len() - 1;
                self.tools_open = false;
                self.map = None;
                self.load(self.active, ctx);
            }
            Act::CloseTab(i) => {
                if i < self.config.pinned {
                } else if self.tabs.len() == 1 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else if i < self.tabs.len() {
                    self.tabs.remove(i);
                    self.map = None;
                    if self.active > i || self.active >= self.tabs.len() {
                        self.active -= 1;
                    }
                    if let Some(s) = self.split {
                        let s = if s > i { s - 1 } else { s };
                        self.split = (self.split != Some(i) && s != self.active && self.tabs.len() > 1).then_some(s);
                        self.config.split = self.split.is_some();
                    }
                    self.load(self.active, ctx);
                }
            }
            Act::SwitchTab(i) => {
                let i = i.min(self.tabs.len() - 1);
                if self.split == Some(i) {
                    self.split = Some(self.active);
                }
                self.active = i;
                self.tools_open = false;
                self.map = None;
                self.address = None;
                self.load(self.active, ctx);
            }
            Act::Activate(row) => {
                let t = self.tab();
                if let Some(e) = t.view.get(row).map(|&i| &t.entries[i]) {
                    let path = t.path.join(&e.name);
                    if e.dir || (archive::kind(&path).is_some() && path.is_file()) {
                        self.go(path, ctx);
                        return;
                    }
                    if path.exists() {
                        self.open(path);
                    } else if device::is(&path) || archive::split(&path).is_some() {
                        // inside an archive the file has to come out first
                        self.start_job(ops::Job::TakeOut(vec![path], ops::After::Open), ctx);
                    }
                }
            }
            Act::Click(row, mods) => self.click(row, mods),
            Act::Cut | Act::Copy => {
                let paths = self.selected_paths();
                let inside = device::is(&self.tab().path) || (!self.tab().path.is_dir() && archive::split(&self.tab().path).is_some());
                if paths.is_empty() {
                } else if !inside {
                    self.set_clipboard(paths, matches!(act, Act::Cut));
                } else {
                    // nothing can be cut out of an archive: it becomes a copy
                    self.start_job(ops::Job::TakeOut(paths, ops::After::Clipboard), ctx);
                }
            }
            Act::Paste => {
                if device::is(&self.tab().path) || !self.read_only() {
                    let into = self.tab().path.clone();
                    // what is on the system clipboard wins: another program may have copied since
                    let paths = clipboard_files();
                    if !paths.is_empty() {
                        let cut = self.clip.as_ref().is_some_and(|c| c.cut && c.paths == paths);
                        if cut {
                            self.clip = None;
                        }
                        self.start_job(if cut { ops::Job::Move(paths, into) } else { ops::Job::Copy(paths, into) }, ctx);
                    }
                }
            }
            Act::Undo => {
                // taking back waits its turn: the running job is not in the history yet
                if self.busy() {
                    self.message = Some(self.text(T::Busy).to_string());
                } else if let Some(undo) = self.history.pop() {
                    self.start_job(ops::Job::Undo(undo), ctx);
                }
            }
            Act::Rename => {
                if let Some(path) = self.selected_paths().first().filter(|_| !self.read_only()) {
                    self.dialog = Some(Dialog::Rename(path.clone(), folder_name(path)));
                }
            }
            Act::Trash => {
                let paths = self.selected_paths();
                if !paths.is_empty() && !self.read_only() {
                    self.dialog = Some(Dialog::Trash(paths));
                }
            }
            Act::NewFolder => {
                if self.read_only() || self.tab().results.is_some() {
                    return;
                }
                let name = ops::free_name(&self.tab().path, self.text(T::NewFolder), true);
                self.dialog = Some(Dialog::NewFolder(folder_name(&name)));
            }
            Act::CopyPath => {
                let paths = self.selected_paths();
                let one = paths.first().unwrap_or(&self.tab().path);
                ctx.copy_text(one.display().to_string());
            }
            Act::SelectAll => {
                let t = self.tab_mut();
                t.selected = t.view.iter().map(|&i| t.entries[i].name.clone()).collect();
            }
            Act::Resort => self.resort(),
            Act::ToggleSplit => {
                self.config.split = self.split.is_none();
                if self.split.take().is_none() {
                    self.tools_open = false;
                    self.map = None;
                    self.open_split(ctx);
                }
            }
            Act::Favorite(p) => {
                if !self.config.favorites.contains(&p) {
                    self.config.favorites.push(p);
                }
            }
            Act::Unfavorite(p) => self.config.favorites.retain(|f| *f != p),
            Act::TogglePin(i) => {
                if i < self.tabs.len() {
                    let pinned = i < self.config.pinned;
                    // the tab moves to the border between pinned and not
                    let to = if pinned { self.config.pinned - 1 } else { self.config.pinned };
                    let shift = |k: usize| {
                        if k == i {
                            to
                        } else if i < to && k > i && k <= to {
                            k - 1
                        } else if to < i && k >= to && k < i {
                            k + 1
                        } else {
                            k
                        }
                    };
                    self.active = shift(self.active);
                    self.split = self.split.map(shift);
                    let tab = self.tabs.remove(i);
                    self.tabs.insert(to, tab);
                    self.config.pinned = if pinned { self.config.pinned - 1 } else { self.config.pinned + 1 };
                }
            }
            Act::Expand(folder) => {
                if self.tree.remove(&folder).is_none() {
                    self.tree.insert(folder.clone(), None);
                    let (tx, ctx) = (self.tree_in.0.clone(), ctx.clone());
                    std::thread::spawn(move || {
                        let inside = extras::subfolders(&folder);
                        let _ = tx.send((folder, inside));
                        ctx.request_repaint();
                    });
                }
            }
            Act::VirusTotal(path) => {
                self.message = Some(self.text(T::Working).to_string());
                self.hashing = Some(extras::fingerprint(path, ctx.clone()));
            }
            Act::ShellMenu => {
                #[cfg(windows)]
                if let Some(window) = self.window {
                    let paths = self.selected_paths();
                    if let Err(e) = crate::win::shell_menu(window, &paths) {
                        self.message = Some(e.message());
                    }
                    self.reload(ctx);
                }
            }
            Act::OpenBin => {
                if let Err(e) = extras::open_bin() {
                    self.message = Some(e.to_string());
                }
            }
            Act::FolderSizes => {
                let t = self.tab();
                let folders = t.view.iter().map(|&i| &t.entries[i]).filter(|e| e.dir).map(|e| t.path.join(&e.name)).collect();
                self.sizes_in = Some(extras::weigh_all(folders, ctx.clone()));
            }
            Act::Search(everywhere) => {
                let drives: Vec<PathBuf> = self.drives.iter().filter(|d| !device::is(&d.mount)).map(|d| d.mount.clone()).collect();
                let t = self.tab_mut();
                if !t.search.trim().is_empty() {
                    let roots = if everywhere { drives } else { vec![t.path.clone()] };
                    t.results = Some(search::start(roots, t.search.clone(), ctx.clone()));
                    t.searching = true;
                    t.loading = None;
                    t.entries.clear();
                    t.view.clear();
                    t.selected.clear();
                    self.tools_open = false;
                    self.map = None;
                }
            }
            Act::Extract => {
                // selected archives, or selected things inside the archive on screen
                let what: Vec<(PathBuf, String)> = self.selected_paths().iter().filter_map(|p| archive::split(p)).collect();
                let here = self.tab().path.clone();
                let into = archive::split(&here).filter(|_| !here.is_dir()).and_then(|(file, _)| file.parent().map(Path::to_path_buf)).unwrap_or(here);
                let what = if what.is_empty() { archive::split(&self.tab().path).map(|(f, _)| (f, String::new())).into_iter().collect() } else { what };
                if !what.is_empty() {
                    self.unpack(what, into, String::new(), ctx);
                }
            }
            Act::Compress => {
                let paths = self.selected_paths();
                if let Some(first) = paths.first().filter(|_| !self.read_only()) {
                    let name = first.file_stem().map_or_else(|| "archive".into(), |s| s.to_string_lossy().into_owned());
                    self.dialog = Some(Dialog::Compress(name, paths, false));
                }
            }
            Act::Map => {
                // asked for from the tools page it is always opened, also when one lies under it
                let open = self.tools_open || self.map.is_none();
                self.tools_open = false;
                self.map = open.then(|| treemap::Map::start(self.tab().path.clone(), ctx.clone()));
                // the list is out of sight under the map: Delete must not reach into it
                self.tab_mut().selected.clear();
            }
            Act::Scan => {
                let (tx, rx) = channel();
                let root = self.tab().path.clone();
                let cancel = Arc::new(AtomicBool::new(false));
                self.cleaner = Cleaner { root: root.clone(), found: Vec::new(), scanning: Some(rx), cancel: cancel.clone(), scanned: false };
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(clean::scan(&root, &cancel));
                    ctx.request_repaint();
                });
            }
        }
    }

    fn click(&mut self, row: usize, mods: Modifiers) {
        let t = self.tab_mut();
        let Some(name) = t.view.get(row).map(|&i| t.entries[i].name.clone()) else { return };
        if mods.shift {
            let (a, b) = (t.anchor.min(row), t.anchor.max(row).min(t.view.len() - 1));
            t.selected = t.view[a..=b].iter().map(|&i| t.entries[i].name.clone()).collect();
        } else if mods.command {
            if !t.selected.remove(&name) {
                t.selected.insert(name);
            }
            t.anchor = row;
        } else {
            t.selected = HashSet::from([name]);
            t.anchor = row;
        }
        t.cursor = row;
    }

    fn keys(&mut self, ctx: &egui::Context) {
        // egui swallows the press of Ctrl+V when the clipboard holds files and no text, but the
        // release still arrives. A release with no press before it is that paste, also when Ctrl
        // was let go first.
        let mut pasted = false;
        for event in ctx.input(|i| i.events.clone()) {
            if let egui::Event::Key { key: Key::V, pressed, modifiers, .. } = event {
                if pressed {
                    self.v_pressed = true;
                } else {
                    pasted |= modifiers.command || !self.v_pressed;
                    self.v_pressed = false;
                }
            }
        }
        // a dialog or a text box keeps the keys to itself
        if self.dialog.is_some() || self.settings_open || ctx.egui_wants_keyboard_input() {
            return;
        }
        let cmd = Modifiers::COMMAND;
        let pressed = |m: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(m, k));
        if pressed(cmd, Key::T) {
            self.acts.push(Act::NewTab(self.tab().path.clone()));
        }
        if pressed(cmd, Key::W) {
            self.acts.push(Act::CloseTab(self.active));
        }
        if self.tools_open {
            if pressed(Modifiers::NONE, Key::Escape) {
                self.tools_open = false;
            }
            return;
        }
        for event in ctx.input(|i| i.events.clone()) {
            match event {
                egui::Event::Copy => self.acts.push(Act::Copy),
                egui::Event::Cut => self.acts.push(Act::Cut),
                _ => {}
            }
        }
        if pasted {
            self.acts.push(Act::Paste);
        }
        if pressed(cmd, Key::Z) {
            self.acts.push(Act::Undo);
        }
        if pressed(cmd, Key::A) {
            self.acts.push(Act::SelectAll);
        }
        if pressed(cmd, Key::L) {
            self.address = Some(self.tab().path.display().to_string());
        }
        if pressed(cmd, Key::F) {
            self.focus_search = true;
        }
        if pressed(cmd, Key::H) {
            self.config.hidden = !self.config.hidden;
            self.acts.push(Act::Resort);
        }
        if pressed(cmd | Modifiers::SHIFT, Key::N) {
            self.acts.push(Act::NewFolder);
        }
        if pressed(Modifiers::ALT, Key::ArrowLeft) {
            self.acts.push(Act::Back);
        }
        if pressed(Modifiers::ALT, Key::ArrowRight) {
            self.acts.push(Act::Forward);
        }
        if pressed(Modifiers::NONE, Key::Backspace) {
            self.acts.push(Act::Up);
        }
        if pressed(Modifiers::NONE, Key::F3) {
            self.acts.push(Act::ToggleSplit);
        }
        if pressed(Modifiers::ALT, Key::P) {
            self.config.preview = !self.config.preview;
        }
        if pressed(Modifiers::NONE, Key::F5) {
            self.acts.push(Act::Refresh);
        }
        if pressed(Modifiers::NONE, Key::F2) {
            self.acts.push(Act::Rename);
        }
        if pressed(Modifiers::NONE, Key::Delete) {
            self.acts.push(Act::Trash);
        }
        if pressed(Modifiers::NONE, Key::Enter) {
            self.acts.push(Act::Activate(self.tab().cursor));
        }
        if pressed(Modifiers::NONE, Key::Escape) {
            if self.map.take().is_none() && self.tab().results.is_some() {
                let back = self.tab().path.clone();
                self.acts.push(Act::Go(back));
            } else {
                self.tab_mut().selected.clear();
            }
        }
        let shift = ctx.input(|i| i.modifiers.shift);
        let last = self.tab().view.len().saturating_sub(1);
        let now = self.tab().cursor;
        let fresh = self.tab().selected.is_empty();
        let step = if self.config.grid { self.per_row.max(1) } else { 1 };
        let mut moves = vec![(Key::ArrowDown, if fresh { now } else { (now + step).min(last) }), (Key::ArrowUp, now.saturating_sub(step)), (Key::Home, 0), (Key::End, last)];
        if self.config.grid {
            moves.extend([(Key::ArrowRight, (now + 1).min(last)), (Key::ArrowLeft, now.saturating_sub(1))]);
        }
        for (key, to) in moves {
            let mods = if shift { Modifiers::SHIFT } else { Modifiers::NONE };
            if pressed(mods, key) {
                self.click(to, mods);
                self.tab_mut().scroll_to = Some(to);
            }
        }
    }

    /// Takes the picture asked for on the command line, then closes.
    fn shoot(&mut self, ctx: &egui::Context) {
        let Some((path, at)) = &self.screenshot else { return };
        if Instant::now() < *at {
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        let path = path.clone();
        self.screenshot = None;
        let done = ctx.clone();
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
            let rgba: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
            if let Err(e) = image::save_buffer(&path, &rgba, img.size[0] as u32, img.size[1] as u32, image::ExtendedColorType::Rgba8) {
                eprintln!("{e}");
            }
            done.send_viewport_cmd(egui::ViewportCommand::Close);
        })));
        ctx.request_repaint();
    }
}

impl App {
    /// What happens before drawing, also while the window is hidden.
    fn step(&mut self, ctx: &egui::Context) {
        self.receive(ctx);
        #[cfg(windows)]
        let hidden = self.keep_in_tray(ctx);
        #[cfg(not(windows))]
        let hidden = false;
        if !hidden {
            self.guard_close(ctx);
        }
        self.fit_screen(ctx);
        for Working { run, meter, .. } in &mut self.jobs {
            meter.measure(run.progress.bytes.load(Ordering::Relaxed), run.progress.pause.load(Ordering::Relaxed));
        }
        self.media.receive(ctx);
        // Ctrl with + - 0 is egui's own zoom
        self.config.zoom = (ctx.zoom_factor() * 100.0).round() as u16;
        // other programs may have changed the folder while the window was away
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        // a phone or a stick plugged in shows up without being asked for
        if focused && !cfg!(test) {
            if self.drives_in.is_none() && self.drives_read.elapsed() >= DRIVES_EVERY {
                self.drives_read = Instant::now();
                self.drives_in = Some(drives(ctx.clone()));
            }
            ctx.request_repaint_after(DRIVES_EVERY);
        }
        if focused && !self.was_focused && self.jobs.is_empty() {
            self.load(self.active, ctx);
        }
        self.was_focused = focused;
        let shown = self.tabs[self.active].path.clone();
        let other = self.split.map(|i| self.tabs[i].path.clone());
        match &other {
            Some(o) => self.watcher.follow(&[&shown, o]),
            None => self.watcher.follow(&[&shown]),
        }
        if self.watcher.changed() && self.jobs.is_empty() {
            self.reload(ctx);
        }
        if !self.jobs.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        self.shoot(ctx);
    }

    fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let system_dark = ctx.input(|i| i.raw.system_theme) == Some(egui::Theme::Dark);
        self.palette = theme::pick(self.config.theme, system_dark);
        theme::apply(&ctx, self.palette);
        self.keys(&ctx);
        self.drop_on = None;
        crate::ui::draw(self, ui);
        self.drops(&ctx);
        for act in std::mem::take(&mut self.acts) {
            self.run(act, &ctx);
        }
        self.config.tabs = self.tabs.iter().map(|t| t.path.clone()).collect();
        self.config.active = self.active;
        // saved when something changed and no button is held (not on every step of a slider)
        if !self.keep_settings && self.config != self.saved && !ctx.input(|i| i.pointer.any_down()) {
            self.config.save();
            self.saved = self.config.clone();
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.step(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.frame(ui);
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.cleaner.cancel.store(true, Ordering::Relaxed);
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        // solid unless asked for: the hair lines between panels would show the desktop
        if self.config.transparency == 0 {
            self.palette.bg.to_normalized_gamma_f32()
        } else {
            [0.0; 4]
        }
    }
}

#[cfg(test)]
#[path = "uitest.rs"]
mod uitest;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_results_follow_a_rename_and_drop_what_is_gone() {
        let d = std::env::temp_dir().join(format!("racko-test-results-{}", std::process::id()));
        std::fs::create_dir_all(d.join("sub")).unwrap();
        std::fs::write(d.join("sub/n.txt"), "1").unwrap();
        let entry = |p: PathBuf| Entry { name: p.to_string_lossy().into_owned(), key: folder_name(&p), dir: false, size: 1, modified: None, hidden: false, cloud: 0 };
        let mut tab = Tab::new(d.clone());
        tab.results = Some(search::start(vec![d.join("sub")], "nothing".into(), egui::Context::default()));
        tab.entries = vec![entry(d.join("sub/n.txt")), entry(d.join("sub/gone.txt"))];
        std::fs::rename(d.join("sub/n.txt"), d.join("sub/New.txt")).unwrap();
        tab.renamed(&d.join("sub/n.txt"), &d.join("sub/New.txt"));
        tab.forget_missing();
        assert_eq!(tab.entries.len(), 1);
        assert_eq!((Path::new(&tab.entries[0].name), tab.entries[0].key.as_str()), (d.join("sub/New.txt").as_path(), "new.txt"));
        assert!(tab.selected.contains(&tab.entries[0].name));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
