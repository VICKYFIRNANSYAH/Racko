// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Reading folders, ordering them and formatting what is shown.

use std::cmp::Ordering;
use std::io;
use std::path::Path;
use std::time::SystemTime;

pub struct Entry {
    pub name: String,
    /// lower case, for sorting and searching without allocating again
    pub key: String,
    pub dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub hidden: bool,
    /// 0 an ordinary file, 1 only in the cloud (OneDrive), 2 kept on this device
    pub cloud: u8,
}

impl Entry {
    pub fn ext(&self) -> &str {
        match self.key.rsplit_once('.') {
            Some((stem, ext)) if !self.dir && !stem.is_empty() => ext,
            _ => "",
        }
    }
}

#[cfg(windows)]
fn is_hidden(_name: &str, meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x2 != 0
}

#[cfg(windows)]
fn cloud_state(meta: &std::fs::Metadata) -> u8 {
    use std::os::windows::fs::MetadataExt;
    let a = meta.file_attributes();
    if a & 0x0040_0000 != 0 {
        1
    } else if a & 0x0008_0000 != 0 {
        2
    } else {
        0
    }
}

#[cfg(not(windows))]
fn cloud_state(_meta: &std::fs::Metadata) -> u8 {
    0
}

#[cfg(not(windows))]
fn is_hidden(name: &str, _meta: &std::fs::Metadata) -> bool {
    name.starts_with('.')
}

/// The folder's entries, unordered. An entry that cannot be read is left out.
pub fn list(dir: &Path) -> io::Result<Vec<Entry>> {
    if crate::device::is(dir) {
        return crate::device::list(dir);
    }
    if !dir.is_dir() {
        if let Some((file, inner)) = crate::archive::split(dir) {
            return crate::archive::list(&file, &inner);
        }
    }
    let mut out = Vec::new();
    for item in std::fs::read_dir(dir)?.flatten() {
        // on Windows this comes with the listing itself: no extra call per file
        let Ok(mut meta) = item.metadata() else { continue };
        let name = item.file_name().to_string_lossy().into_owned();
        let hidden = is_hidden(&name, &meta);
        let cloud = cloud_state(&meta);
        if meta.file_type().is_symlink() {
            // show a link as what it points at; a broken one stays a file
            meta = std::fs::metadata(item.path()).unwrap_or(meta);
        }
        out.push(Entry { key: name.to_lowercase(), name, dir: meta.is_dir(), size: meta.len(), modified: meta.modified().ok(), hidden, cloud });
    }
    Ok(out)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SortBy {
    Name,
    Size,
    Type,
    Modified,
}

impl SortBy {
    pub const ALL: [SortBy; 4] = [SortBy::Name, SortBy::Size, SortBy::Type, SortBy::Modified];
}

/// Compares lower-case names so that "file2" comes before "file10".
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    loop {
        match (a.first(), b.first()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let run = |s: &[u8]| s.iter().take_while(|c| c.is_ascii_digit()).count();
                let (i, j) = (run(a), run(b));
                let trim = |s: &[u8]| s.iter().position(|&c| c != b'0').map_or(s.len(), |p| p);
                let (m, n) = (&a[trim(&a[..i])..i], &b[trim(&b[..j])..j]);
                match m.len().cmp(&n.len()).then_with(|| m.cmp(n)) {
                    Ordering::Equal => {
                        a = &a[i..];
                        b = &b[j..];
                    }
                    other => return other,
                }
            }
            (Some(x), Some(y)) => match x.cmp(y) {
                Ordering::Equal => {
                    a = &a[1..];
                    b = &b[1..];
                }
                other => return other,
            },
        }
    }
}

/// A lower-case name against what was typed: a part of the name, or patterns with `*` and `?`
/// separated by `;`.
pub fn matches(name: &str, needle: &str) -> bool {
    if !needle.contains(['*', '?', ';']) {
        return name.contains(needle);
    }
    needle.split(';').map(str::trim).filter(|p| !p.is_empty()).any(|p| wildcard(name.as_bytes(), p.as_bytes()))
}

fn wildcard(name: &[u8], pattern: &[u8]) -> bool {
    let (mut n, mut p) = (0, 0);
    // where to resume after the last star
    let mut star: Option<(usize, usize)> = None;
    while n < name.len() {
        match pattern.get(p) {
            Some(b'*') => {
                star = Some((n, p));
                p += 1;
            }
            Some(&c) if c == b'?' || c == name[n] => {
                n += 1;
                p += 1;
            }
            _ => match star {
                Some((sn, sp)) => {
                    star = Some((sn + 1, sp));
                    n = sn + 1;
                    p = sp + 1;
                }
                None => return false,
            },
        }
    }
    pattern[p..].iter().all(|&c| c == b'*')
}

/// Indexes of the entries to show, in order: folders first, filtered by `needle` (lower case).
pub fn view(entries: &[Entry], needle: &str, hidden: bool, by: SortBy, ascending: bool) -> Vec<usize> {
    let mut out: Vec<usize> = (0..entries.len()).filter(|&i| (hidden || !entries[i].hidden) && matches(&entries[i].key, needle)).collect();
    out.sort_unstable_by(|&i, &j| {
        let (a, b) = (&entries[i], &entries[j]);
        let order = match by {
            SortBy::Name => Ordering::Equal,
            SortBy::Size => a.size.cmp(&b.size),
            SortBy::Type => a.ext().cmp(b.ext()),
            SortBy::Modified => a.modified.cmp(&b.modified),
        }
        .then_with(|| natural(&a.key, &b.key));
        b.dir.cmp(&a.dir).then(if ascending { order } else { order.reverse() })
    });
    out
}

/// 1024-based with two significant decimals at most: "512 B", "3.45 KB", "134 KB".
pub fn size(bytes: u64, decimal: char) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1000.0 && unit < 3 {
        value /= 1024.0;
        unit += 1;
    }
    let places = if value < 10.0 { 2 } else if value < 100.0 { 1 } else { 0 };
    let text = format!("{value:.places$}").replace('.', &decimal.to_string());
    format!("{text} {}", ["KB", "MB", "GB", "TB"][unit])
}

pub fn date(time: Option<SystemTime>) -> String {
    time.map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, dir: bool, size: u64) -> Entry {
        Entry { name: name.into(), key: name.to_lowercase(), dir, size, modified: None, hidden: name.starts_with('.'), cloud: 0 }
    }

    #[test]
    fn numbers_sort_by_value() {
        assert_eq!(natural("file2", "file10"), Ordering::Less);
        assert_eq!(natural("a007", "a7"), Ordering::Equal);
        assert_eq!(natural("b", "a1"), Ordering::Greater);
    }

    #[test]
    fn folders_first_then_filter_and_order() {
        let all = [entry("b.txt", false, 5), entry("zed", true, 0), entry("a.txt", false, 9), entry(".secret", false, 1)];
        assert_eq!(view(&all, "", false, SortBy::Name, true), [1, 2, 0]);
        assert_eq!(view(&all, "", false, SortBy::Size, false), [1, 2, 0]);
        assert_eq!(view(&all, "txt", false, SortBy::Name, false), [0, 2]);
        assert_eq!(view(&all, "", true, SortBy::Name, true), [1, 3, 2, 0]);
    }

    #[test]
    fn patterns() {
        assert!(matches("report.pdf", "port"));
        assert!(matches("report.pdf", "*.pdf") && matches("a.jpg", "*.pdf; *.jpg") && matches("abc", "a?c*"));
        assert!(!matches("report.pdfx", "*.pdf") && !matches("abc", "a?d"));
    }

    #[test]
    fn sizes() {
        assert_eq!(size(512, '.'), "512 B");
        assert_eq!(size(3533, '.'), "3.45 KB");
        assert_eq!(size(1536 * 1024, ','), "1,50 MB");
    }
}
