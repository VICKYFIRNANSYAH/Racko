// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Settings and open tabs, kept as `key=value` lines.

use crate::fs::SortBy;
use crate::i18n::Lang;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub struct Config {
    pub lang: Lang,
    /// 0 follows the system, 1.. is theme::THEMES[n - 1]
    pub theme: usize,
    /// percent, 0 is solid
    pub transparency: u8,
    pub hidden: bool,
    pub sort: SortBy,
    pub ascending: bool,
    pub tabs: Vec<PathBuf>,
    pub grid: bool,
    pub preview: bool,
    /// widths of the size, type and date columns
    pub columns: [u16; 3],
    pub zoom: u16,
    pub active: usize,
    pub favorites: Vec<PathBuf>,
    /// the first tabs that are pinned
    pub pinned: usize,
    pub split: bool,
    /// closing the window keeps Racko in the tray (Windows)
    pub tray: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config { lang: Lang::En, theme: 1, transparency: 0, hidden: false, sort: SortBy::Name, ascending: true, tabs: Vec::new(), active: 0, grid: false, preview: false, columns: [90, 100, 140], zoom: 100, favorites: Vec::new(), pinned: 0, split: false, tray: false }
    }
}

impl Config {
    pub fn parse(text: &str) -> Config {
        let mut c = Config::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            match key {
                "lang" => c.lang = Lang::from_code(value).unwrap_or_default(),
                "theme" => c.theme = value.parse().ok().filter(|&n| n <= crate::theme::THEMES.len()).unwrap_or(1),
                "transparency" => c.transparency = value.parse().unwrap_or(0).min(60),
                "hidden" => c.hidden = value == "1",
                "sort" => c.sort = SortBy::ALL.into_iter().find(|s| format!("{s:?}") == value).unwrap_or(SortBy::Name),
                "ascending" => c.ascending = value != "0",
                "tab" => c.tabs.push(PathBuf::from(value)),
                "fav" => c.favorites.push(PathBuf::from(value)),
                "pinned" => c.pinned = value.parse().unwrap_or(0),
                "split" => c.split = value == "1",
                "tray" => c.tray = value == "1",
                "active" => c.active = value.parse().unwrap_or(0),
                "grid" => c.grid = value == "1",
                "preview" => c.preview = value == "1",
                "columns" => {
                    for (slot, v) in c.columns.iter_mut().zip(value.split(',')) {
                        *slot = v.parse().unwrap_or(*slot).clamp(50, 400);
                    }
                }
                "zoom" => c.zoom = value.parse().unwrap_or(100).clamp(60, 250),
                _ => {}
            }
        }
        c
    }

    pub fn write(&self) -> String {
        let mut s = format!(
            "lang={}\ntheme={}\ntransparency={}\nhidden={}\nsort={:?}\nascending={}\nactive={}\n",
            self.lang.code(), self.theme, self.transparency, self.hidden as u8, self.sort, self.ascending as u8, self.active
        );
        let [a, b, d] = self.columns;
        s.push_str(&format!("grid={}\npreview={}\ncolumns={a},{b},{d}\nzoom={}\n", self.grid as u8, self.preview as u8, self.zoom));
        s.push_str(&format!("pinned={}\nsplit={}\n", self.pinned, self.split as u8));
        s.push_str(&format!("tray={}\n", self.tray as u8));
        for f in &self.favorites {
            s.push_str(&format!("fav={}\n", f.display()));
        }
        for t in &self.tabs {
            s.push_str(&format!("tab={}\n", t.display()));
        }
        s
    }

    fn file() -> Option<PathBuf> {
        Some(dirs::config_dir()?.join("Racko").join("config.txt"))
    }

    pub fn load() -> Config {
        Self::file().and_then(|f| std::fs::read_to_string(f).ok()).map(|t| Config::parse(&t)).unwrap_or_default()
    }

    /// Written beside the old file and renamed over it, so a crash never leaves half a file.
    pub fn save(&self) {
        let Some(file) = Self::file() else { return };
        let part = file.with_extension("part");
        if std::fs::create_dir_all(file.parent().unwrap_or(&file)).is_ok() && std::fs::write(&part, self.write()).is_ok() {
            let _ = std::fs::rename(part, file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read_back() {
        let c = Config { lang: Lang::Id, theme: 3, transparency: 20, hidden: true, sort: SortBy::Size, ascending: false, tabs: vec!["a b".into(), "c=d".into()], active: 1, grid: true, preview: true, columns: [60, 70, 200], zoom: 125, favorites: vec!["f".into()], pinned: 1, split: true, tray: true };
        assert_eq!(Config::parse(&c.write()), c);
        assert_eq!(Config::parse("theme=99\nlang=xx\ntransparency=200"), Config { transparency: 60, ..Config::default() });
    }
}
