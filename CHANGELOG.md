# Changelog

## 0.3.1 - 2026-12-26

### Added

- Phones and cameras connected by USB show under Locations on Windows. Their folders open like
  any other, files are copied off them and onto them, and nothing on them is deleted or renamed
- The copyright line in Settings follows the current year

### Fixed

- A phone that File Explorer showed did not appear in Racko
- A drive plugged in while Racko had focus only showed after switching away or pressing F5

## 0.3.0 - 2026-12-25

### Added

- A progress card with percentage, speed, time left, pause and cancel
- Several copies, moves, deletes and archive jobs run at once
- A Windows installer, `.deb` and `.rpm` packages for Linux, and downloads for macOS
- Interface tests that click, drag and type in the window and check the files on disk
- The path sits in the toolbar as names to click; a click beside them lets a path be typed
- Drives show how full they are
- "Today" and "Yesterday" in the date column

### Changed

- A new look: steel and copper for the light and dark themes, a clearer file list, and a filled
  button for what a dialog is about to do
- File icons show their kind with a symbol and a colour: picture, video, audio, archive, PDF,
  document, sheet, slides, code, script, program, disc image and font
- What changed in the last three hours has a green dot instead of a green name
- On Linux the drive list leaves out Docker's mounts
- The tools page: how full the drive is, then a card for each tool; the cleaner's finds show their
  sum and share, can be looked at before they are removed, and the scan can be cancelled
- The disk map has a list beside it, biggest first
- As in Explorer, dragging onto another drive copies; hold Shift to move
- F2 selects the name without its extension

### Fixed

- Taking a picture with `--screenshot` no longer overwrites the saved settings.
- Closing the window during a copy left a half copied file under the real name; now it asks first, and a file only gets its name once it is whole
- The disk map had no button to close it, and asking for it from the tools page could close it
- No menu on the empty space under the files, so no New folder or Paste there
- Pasting a file list did nothing when Ctrl was let go before V
- Delete or paste asked for while another job ran was silently ignored
- The window could open taller than the screen, hiding the status bar
- Packing one big file showed no progress and could not be paused
- On macOS, a big file copied to another drive showed no progress and could not be paused or cancelled half way
- Undo did not bring back what was deleted from a folder reached through a link or, on Windows, a short 8.3 name

## 0.2.0 (not released yet)

### Added

- ZIP and 7z creation and extraction, RAR reading, archives browsed like folders
- Search in subfolders and on every drive
- Disk usage map
- Copies keep the dates of files and folders
- Undo, the system clipboard, drag and drop, and refresh when a folder changes
- Thumbnails, a preview pane, icons by file type and adjustable columns
- Split view, a folder tree, favorites, pinned tabs and folder sizes
- Look a file up on VirusTotal by its fingerprint; the file itself is not sent
- On Windows: Explorer's right-click menu, a tray icon and OneDrive status
- Start at sign-in, the Recycle Bin in the sidebar, and Polish
- Progress, pause and cancel in the middle of a big file (Windows and Linux)

### Fixed

- Renaming could replace another file whose name differed only in case
- Renaming a search result could rename a different file
- A failed extraction left an empty folder; several archives went into one folder
- Undoing a move out of an archive failed
- The disk map ignored Back and kept the hidden selection
- The cleaner dropped items from its list before the removal was confirmed
- Folders holding links could not be copied
- Opening or copying a large file from an archive froze the window

### Changed

- The license is now GPL-3.0-only with the terms in `NOTICE` (0.1 was under MIT)
- RAR reading uses a newer UnRAR, which includes the fix for CVE-2025-8088
