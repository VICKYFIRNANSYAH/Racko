// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! What leans on the system: its bin, starting at sign-in and folder sizes.

use eframe::egui;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{channel, Receiver};

/// Shows the Recycle Bin or Trash of the system.
pub fn open_bin() -> io::Result<()> {
    let mut command = if cfg!(windows) {
        let mut c = Command::new("explorer");
        c.arg("shell:RecycleBinFolder");
        c
    } else if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        c.arg(dirs::home_dir().unwrap_or_default().join(".Trash"));
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg("trash:///");
        c
    };
    command.spawn().map(drop)
}

#[cfg(windows)]
fn reg(args: &[&str]) -> io::Result<bool> {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    Ok(Command::new("reg").args(args).creation_flags(NO_WINDOW).output()?.status.success())
}

#[cfg(windows)]
const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(windows)]
pub fn starts_at_login() -> bool {
    reg(&["query", RUN, "/v", "Racko"]).unwrap_or(false)
}

#[cfg(windows)]
pub fn set_start_at_login(on: bool) -> io::Result<()> {
    let done = if on {
        let program = format!("\"{}\"", std::env::current_exe()?.display());
        reg(&["add", RUN, "/v", "Racko", "/t", "REG_SZ", "/d", &program, "/f"])?
    } else {
        reg(&["delete", RUN, "/v", "Racko", "/f"])?
    };
    done.then_some(()).ok_or_else(|| io::Error::other("reg.exe failed"))
}

#[cfg(not(windows))]
fn login_file() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        Some(dirs::home_dir()?.join("Library/LaunchAgents/racko.plist"))
    } else {
        Some(dirs::config_dir()?.join("autostart/racko.desktop"))
    }
}

#[cfg(not(windows))]
pub fn starts_at_login() -> bool {
    login_file().is_some_and(|f| f.is_file())
}

#[cfg(not(windows))]
pub fn set_start_at_login(on: bool) -> io::Result<()> {
    let file = login_file().ok_or_else(|| io::Error::other("no home folder"))?;
    if !on {
        return match std::fs::remove_file(file) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    let program = std::env::current_exe()?.display().to_string();
    let text = if cfg!(target_os = "macos") {
        let program = program.replace('&', "&amp;").replace('<', "&lt;");
        format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict><key>Label</key><string>racko</string><key>ProgramArguments</key><array><string>{program}</string></array><key>RunAtLoad</key><true/></dict></plist>\n")
    } else {
        format!("[Desktop Entry]\nType=Application\nName=Racko\nExec=\"{program}\"\n")
    };
    std::fs::create_dir_all(file.parent().unwrap_or(&file))?;
    std::fs::write(file, text)
}

/// The SHA-256 of a file, worked out on a thread.
pub fn fingerprint(path: PathBuf, ctx: egui::Context) -> Receiver<io::Result<String>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(sha256(&path));
        ctx.request_repaint();
    });
    rx
}

fn sha256(path: &Path) -> io::Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 256 * 1024];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// The size of each folder, one answer at a time.
pub fn weigh_all(folders: Vec<PathBuf>, ctx: egui::Context) -> Receiver<(PathBuf, u64)> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let never = AtomicBool::new(false);
        for folder in folders {
            let bytes = crate::treemap::weigh(&folder, &never);
            if tx.send((folder, bytes)).is_err() {
                return;
            }
            ctx.request_repaint();
        }
    });
    rx
}

/// The folders directly inside `dir`, by name, without hidden ones.
pub fn subfolders(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<crate::fs::Entry> = crate::fs::list(dir).unwrap_or_default();
    found.retain(|e| e.dir && !e.hidden);
    found.sort_by(|a, b| crate::fs::natural(&a.key, &b.key));
    found.into_iter().map(|e| dir.join(e.name)).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn fingerprint_of_a_known_text() {
        let f = std::env::temp_dir().join(format!("racko-test-sha-{}", std::process::id()));
        std::fs::write(&f, "abc").unwrap();
        assert_eq!(super::sha256(&f).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        std::fs::remove_file(f).unwrap();
    }
}
