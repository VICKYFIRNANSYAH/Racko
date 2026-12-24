# Racko

**Everything in its rack.** A free, open source file manager for Windows, Linux and macOS,
written in Rust with [egui](https://github.com/emilk/egui).

By **Muhammad Vicky Firnansyah** ([@VICKYFIRNANSYAH](https://github.com/VICKYFIRNANSYAH)).

## Features

- Tabs in the title bar, favorites and drives in a sidebar, a clickable path bar
- List and thumbnail views, a preview pane, split view, a folder tree, sortable columns
- Favorites, pinned tabs, folder sizes on request, green names for files changed lately
- A file can be looked up on VirusTotal by its SHA-256: only that fingerprint leaves the machine
- On Windows: Explorer's right-click menu, a tray icon and OneDrive status
- Can start when you sign in
- Copy, cut and paste (also with other programs), drag and drop, undo. Dragging onto another
  drive copies; hold Shift to move, Ctrl to copy on the same drive
- Never overwrites: a taken name becomes "name (2)". Delete goes to the Recycle Bin or Trash
- Copies keep their dates. Every long job has a card with percentage, speed, time left, pause
  and cancel, and several jobs run at once; one that would clash with another waits
- A file gets its name only once it is whole, and closing during a job asks first
- ZIP and 7z both ways and RAR reading; an archive is browsed like a folder, and one with a
  password can be extracted
- Search in subfolders or on every drive, with patterns such as `*.pdf;*.jpg`
- A disk usage map, and a developer cleaner that finds `target`, `node_modules` and
  `__pycache__` folders that can be rebuilt
- Six themes, window transparency, eight languages: English, Indonesian, Malay, Spanish,
  French, German, Portuguese and Polish

## Keyboard

| Keys | Action |
|---|---|
| Ctrl+T, Ctrl+W | new tab, close tab |
| Alt+Left, Alt+Right, Backspace | back, forward, up |
| Ctrl+L, Ctrl+F | type a path, search |
| Enter, Ctrl+Enter (in the search box) | search subfolders, search every drive |
| Ctrl+C, Ctrl+X, Ctrl+V | copy, cut, paste |
| Ctrl+Z, Ctrl+A | undo, select all |
| F2, Delete | rename, move to the Recycle Bin or Trash |
| Ctrl+Shift+N | new folder |
| Ctrl+H, Alt+P, F3 | hidden files, preview pane, split view |
| Ctrl with +, -, 0 | zoom |
| F5, Esc | refresh, leave the search, map or selection |

On macOS, use Cmd where this says Ctrl.

## Install on Windows

Run `Racko-<version>-setup.exe`. It installs for your user only, so no administrator is needed,
and can be removed from Settings > Apps. To build the installer yourself, install
[Inno Setup 6](https://jrsoftware.org/isinfo.php) and run `ISCC installer\racko.iss` after
`cargo build --release`.

## Build

You need a recent stable [Rust](https://rustup.rs) and a C++ compiler (for RAR): the Visual
Studio Build Tools on Windows, `g++` on Linux, the Xcode command line tools on macOS. To run it on
Linux, `libxkbcommon` and OpenGL have to be installed, which they are on most desktops.

```sh
cargo build --release
```

The program is `target/release/racko` (`racko.exe` on Windows). A folder to open can be given as
its argument.

```sh
cargo test
cargo clippy --all-targets
```

The tests in `src/uitest.rs` drive the window with clicks, drags and keys and check the files on
disk. They open no real window and leave your clipboard and settings alone.

## Status and known limits

Early. Developed and tried on Windows. Linux and macOS are built and tested by CI, but the
window has not been tried by hand there yet.

- Opening or copying a file out of a password-protected archive does not ask for the password
  yet: extract the archive first.
- Search stops at 10,000 results.
- On Linux, a file whose name is not valid UTF-8 is shown but cannot be worked on.
- On macOS a copy shows progress per file only, and deleted items are restored with Finder, not
  with undo.
- Links are copied as links, which Windows only allows in Developer Mode or as administrator.

## License

Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH).

[GNU General Public License v3.0 only](LICENSE), with the additional terms in [NOTICE](NOTICE).
In short, and the two files are what counts:

- You may use, study, change and share Racko.
- Keep the author's name and the notices, also in the program's Settings window.
- Mark a changed version as changed. The name "Racko" and its logo are not licensed to you.
- If you share the program or a changed version, share its source code under the same license.

There is no warranty. Versions published earlier under the MIT License stay available under it
to those who have them.

RAR reading uses UnRAR under its own license, which forbids using it to make a RAR compressor:
see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
