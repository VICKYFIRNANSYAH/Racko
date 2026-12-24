# Changelog

## 0.2.0 (not released yet)

### Added

- ZIP and 7z creation and extraction, RAR reading, archives browsed like folders
- Search in subfolders and on every drive
- Disk usage map
- Copies keep the dates of files and folders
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
