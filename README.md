<p align="center">
  <img src="docs/logo.svg" width="96" height="96" alt="Racko logo">
</p>

<h1 align="center">Racko</h1>

<p align="center">
  <b>Everything in its rack.</b><br>
  A free, open source file manager for Windows, Linux and macOS,<br>
  written in Rust with <a href="https://github.com/emilk/egui">egui</a>.
</p>

<p align="center">
  <a href="https://github.com/VICKYFIRNANSYAH/Racko/releases/latest"><img src="https://img.shields.io/github/v/release/VICKYFIRNANSYAH/Racko?color=a4471f" alt="Latest release"></a>
  <a href="https://github.com/VICKYFIRNANSYAH/Racko/releases"><img src="https://img.shields.io/github/downloads/VICKYFIRNANSYAH/Racko/total?color=a4471f" alt="Total downloads"></a>
  <a href="https://github.com/VICKYFIRNANSYAH/Racko/actions/workflows/ci.yml"><img src="https://github.com/VICKYFIRNANSYAH/Racko/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <a href="#download"><img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-a4471f" alt="Platforms: Windows, Linux and macOS"></a>
  <a href="#build-from-source"><img src="https://img.shields.io/badge/built%20with-Rust-a4471f?logo=rust&logoColor=white" alt="Built with Rust"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a4471f" alt="License: GPL-3.0"></a>
</p>

## Download

<p align="center">
  <a href="https://github.com/VICKYFIRNANSYAH/Racko/releases/latest/download/Racko-windows-x64-setup.exe"><img src="docs/buttons/windows.svg" alt="Download the latest Racko for Windows"></a>
</p>
<p align="center">
  <a href="https://github.com/VICKYFIRNANSYAH/Racko/releases/latest/download/Racko-linux-x86_64.deb"><img src="docs/buttons/linux-deb.svg" alt="Download the latest Racko for Debian, Ubuntu and Mint"></a>
  <a href="https://github.com/VICKYFIRNANSYAH/Racko/releases/latest/download/Racko-linux-x86_64.rpm"><img src="docs/buttons/linux-rpm.svg" alt="Download the latest Racko for Fedora and openSUSE"></a>
</p>
<p align="center">
  <a href="https://github.com/VICKYFIRNANSYAH/Racko/releases/latest/download/Racko-macos-arm64.zip"><img src="docs/buttons/macos-arm.svg" alt="Download the latest Racko for a Mac with Apple Silicon"></a>
  <a href="https://github.com/VICKYFIRNANSYAH/Racko/releases/latest/download/Racko-macos-x64.zip"><img src="docs/buttons/macos-intel.svg" alt="Download the latest Racko for a Mac with Intel"></a>
</p>

Another Linux distribution, or no administrator rights? Take the
[portable archive (.tar.gz)](https://github.com/VICKYFIRNANSYAH/Racko/releases/latest/download/Racko-linux-x86_64.tar.gz).

The buttons always give the newest version. Older versions and `SHA256SUMS.txt`, to check what
you downloaded, are on the [releases page](https://github.com/VICKYFIRNANSYAH/Racko/releases).

| System | Needs |
|---|---|
| Windows | Windows 10 or newer, 64-bit |
| Linux | x86_64 with glibc 2.35 or newer (Ubuntu 22.04 and later), OpenGL and `libxkbcommon` |
| macOS | macOS 11 or newer |

### Install

**Windows.** Run the installer. It installs for your user only, so no administrator is needed,
and can be removed from Settings > Apps. The installer is not signed, so Windows SmartScreen may
warn you: choose **More info**, then **Run anyway**.

**Debian, Ubuntu, Mint.** From the folder the file was downloaded to:

```sh
sudo apt install ./Racko-linux-x86_64.deb
```

**Fedora.** On openSUSE use `zypper` in place of `dnf`:

```sh
sudo dnf install ./Racko-linux-x86_64.rpm
```

Either package adds Racko to the applications menu, and is removed with `apt remove racko` or
`dnf remove racko`.

**Other Linux.** Unpack the archive and run:

```sh
tar -xzf Racko-linux-x86_64.tar.gz
./Racko/racko
```

**macOS.** Unzip and move `Racko.app` to Applications. It is not signed with an Apple developer
certificate, so the first start is blocked: open **System Settings > Privacy & Security** and
choose **Open Anyway**.

## Screenshots

![The file list in the dark theme](docs/screenshots/files-dark.png)

| Thumbnails, light theme | Disk map |
|---|---|
| ![Thumbnails in the light theme](docs/screenshots/grid-light.png) | ![The disk map with its list](docs/screenshots/disk-map.png) |

## Features

### Finding your way
- Tabs in the title bar, with pinned tabs, and two panes side by side
- The path as names to click; click beside them to type it
- A sidebar with favorites, the usual folders, a folder tree and every drive with how full it is
- List and thumbnail views, a preview pane, sortable columns, folder sizes on request
- File icons that show their kind, and a dot on what changed in the last three hours
- Search in subfolders or on every drive, with patterns such as `*.pdf;*.jpg`

### Working with files, safely
- Copy, cut and paste (also with other programs), drag and drop, and undo
- **Never overwrites:** a taken name becomes "name (2)". Delete goes to the Recycle Bin or Trash
- Every long job has a card with percentage, speed, time left, pause and cancel; several run at
  once, and one that would clash with another waits
- A file gets its name only once it is whole, and closing during a job asks first
- Copies keep their dates
- ZIP and 7z both ways and RAR reading. An archive is browsed like a folder, and one with a
  password can be extracted

### Tools
- A disk map that shows what takes the room
- A developer cleaner that finds `target`, `node_modules` and `__pycache__` folders that can be
  built again
- A file can be looked up on VirusTotal by its SHA-256: only that fingerprint leaves the machine

### Make it yours
- Six themes, window transparency and zoom
- Eight languages: English, Indonesian, Malay, Spanish, French, German, Portuguese and Polish
- Can start when you sign in
- On Windows: Explorer's right-click menu, a tray icon, OneDrive status, and phones and cameras
  connected by USB (set the phone to file transfer and unlock it)

## Keyboard

| Keys | Action |
|---|---|
| Ctrl+T, Ctrl+W | new tab, close tab |
| Alt+Left, Alt+Right, Backspace | back, forward, up |
| Arrows, Home, End | move; hold Shift to select more |
| Enter | open |
| Ctrl+L, Ctrl+F | type a path, search |
| Enter, Ctrl+Enter in the search box | search subfolders, search every drive |
| Ctrl+C, Ctrl+X, Ctrl+V | copy, cut, paste |
| Ctrl+Z, Ctrl+A | undo, select all |
| F2, Delete | rename, move to the Recycle Bin or Trash |
| Ctrl+Shift+N | new folder |
| Ctrl+H, Alt+P, F3 | hidden files, preview pane, split view |
| Ctrl with +, -, 0 | zoom |
| F5, Esc | refresh; leave the search, map, tools or selection |

On macOS, use Cmd where this says Ctrl. Dragging onto another drive copies; hold Shift to move,
or Ctrl to copy on the same drive.

## Build from source

You need a recent stable [Rust](https://rustup.rs) and a C++ compiler (for RAR): the Visual
Studio Build Tools on Windows, `g++` on Linux, the Xcode command line tools on macOS. On Debian
and Ubuntu the headers are:

```sh
sudo apt install g++ libxkbcommon-dev libgl1-mesa-dev libwayland-dev libgtk-3-dev
```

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

The Windows installer is made with [Inno Setup 6](https://jrsoftware.org/isinfo.php):
`ISCC installer\racko.iss` after `cargo build --release`. Pushing a tag such as `v0.3.0` builds
the downloads for all systems and publishes them as a release.

## Status and known limits

Early. Developed and tried on Windows and Linux. macOS is built and tested by CI, but the window
has not been tried by hand there yet.

- Opening or copying a file out of a password-protected archive does not ask for the password
  yet: extract the archive first.
- Search stops at 10,000 results.
- On Linux, a file whose name is not valid UTF-8 is shown but cannot be worked on.
- On macOS, deleted items are restored with Finder, not with undo.
- Links are copied as links, which Windows only allows in Developer Mode or as administrator.

## Contributing

Questions and ideas go to [Discussions](https://github.com/VICKYFIRNANSYAH/Racko/discussions). Bug reports and pull requests are
welcome: see [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).
Report security problems privately, as [SECURITY.md](SECURITY.md) says. What changed in each
version is in [CHANGELOG.md](CHANGELOG.md).

## Author

**Muhammad Vicky Firnansyah** ([@VICKYFIRNANSYAH](https://github.com/VICKYFIRNANSYAH))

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
