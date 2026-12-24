# Third-party notices

Racko is built from other people's libraries. Each keeps its own license; the exact versions are
in `Cargo.lock`, and `cargo metadata` lists the license of every one of them.

The main ones:

| Library | Used for | License |
|---|---|---|
| [eframe / egui](https://github.com/emilk/egui) | window and interface | MIT or Apache-2.0 |
| egui's default fonts | text | OFL-1.1, Ubuntu Font License 1.0 |
| [image](https://github.com/image-rs/image) | thumbnails and previews | MIT or Apache-2.0 |
| [zip](https://github.com/zip-rs/zip2) | ZIP archives | MIT |
| [sevenz-rust2](https://github.com/hasenbanck/sevenz-rust2) | 7z archives | Apache-2.0 |
| [unrar-ng](https://github.com/ttys3/unrar.rs) | RAR reading | MIT or Apache-2.0, plus UnRAR's license below |
| [trash](https://github.com/Byron/trash-rs) | Recycle Bin and Trash | MIT |
| [arboard](https://github.com/1Password/arboard) | system clipboard | MIT or Apache-2.0 |
| [notify](https://github.com/notify-rs/notify) | folder watching | CC0-1.0 |

## UnRAR

RAR reading uses the UnRAR source code, Copyright (c) Alexander Roshal, under this condition:

> UnRAR source code may be used in any software to handle RAR archives without limitations free
> of charge, but cannot be used to develop RAR (WinRAR) compatible archiver and to re-create RAR
> compression algorithm, which is proprietary. Distribution of modified UnRAR source code in
> separate form or as a part of other software is permitted, provided that full text of this
> paragraph, starting from "UnRAR source code" words, is included in license, or in documentation
> if license is not available, and in source code comments of resulting package.
