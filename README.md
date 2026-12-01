# quiet-md-editor

[![crates.io](https://img.shields.io/crates/v/quiet-md-editor.svg)](https://crates.io/crates/quiet-md-editor)
[![docs.rs](https://docs.rs/quiet-md-editor/badge.svg)](https://docs.rs/quiet-md-editor)
[![crates.io downloads](https://img.shields.io/crates/d/quiet-md-editor.svg)](https://crates.io/crates/quiet-md-editor)
[![license](https://img.shields.io/crates/l/quiet-md-editor.svg)](LICENSE)
[![built for Reminder](https://img.shields.io/badge/built%20for-Reminder-orange)](https://reminder.w3cub.com/)

The block Markdown editing and rendering layer from
[Quiet.md](https://github.com/s1dashu/quiet-md), extracted into an embeddable
[GPUI](https://gpui.rs) library. It powers the notes editor in Reminder.

## Built for Reminder

This editor is the notes engine behind [Reminder](https://reminder.w3cub.com/),
a native macOS reminder app with a desktop pet that walks over when something is
due. Reminder is written in Rust + GPUI — no WebView, no JavaScript runtime, and
all data stays on your Mac.

See it in action:

- Website: [https://reminder.w3cub.com/](https://reminder.w3cub.com/)
- App Store: [https://apps.apple.com/app/id6776577400](https://apps.apple.com/app/id6776577400)
- GitHub Releases (macOS builds): [https://github.com/petreminder/reminder/releases](https://github.com/petreminder/reminder/releases)

## Features

- **Block WYSIWYG**: headings, lists, to-dos, quotes, code blocks, rules,
  tables, images, grids and covers
- **Math typesetting**: KaTeX with fonts bundled into the crate
- **Editing tools**: find and replace, drag and drop, selection statistics,
  countdowns, links, attachments, emoji picker and shortcut hints
- **Themes**: Notion, Craft, Obsidian and Feishu, with overridable color tokens
- **Internationalization**: 25 runtime language packs in `src/i18n/*.json`
- **Embedding API**: the `embed` module exposes `EditorView`, `ReminderEdit`,
  `PageWidth` and related hooks so a host can hide the built-in title/cover and
  take over attachment IO and asset paths

## Installation

```sh
cargo add quiet-md-editor
```

or:

```toml
[dependencies]
quiet-md-editor = "0.1"
```

The document engine (`fdl_core`, from upstream Quiet.md's `crates/core`) is
inlined under `src/fdl_core`, so there is no separate document-engine
dependency. The GPUI dependency is `gpui-pre-ext`, a fork of `gpui-pre` 0.3.12
with the nine GPUI extensions this editor needs. Downstream crates do not need
local `[patch.crates-io]` entries.

Minimal embedding example:

```rust
quiet_md_editor::embed::init(quiet_md_editor::embed::library_root(data_dir), cx);
quiet_md_editor::embed::set_language(&locale);
quiet_md_editor::embed::set_accent((light.base, light.hover), (dark.base, dark.hover));
```

The crate has no `main`. See [PORTING.md](PORTING.md) for the GPUI extension
list, asset lookup order and other constraints from the port.

## Relationship to upstream

Upstream: [Quiet.md](https://github.com/s1dashu/quiet-md), a local-first
Markdown desktop app under the MIT license. This repository keeps only the
editing/rendering layer (the relevant parts of its `crates/core` and `src/`),
removes the application shell (sidebar, folders, search, updates, printing,
etc.) and switches icons to the Lucide set bundled in gpui-kit. The
file-by-file differences and the reasoning behind each removal are documented
in [PORTING.md](PORTING.md). The document engine `fdl_core` also comes from the
upstream `crates/core`.

## Layout

```
.
├── src/           editor implementation (editor/, i18n/, themes, embed API, …)
├── assets/        KaTeX fonts and built-in theme CSS (embedded by build.rs)
├── build.rs       asset packing + Windows icon/version info
├── PORTING.md     complete porting notes from Quiet.md
└── README.md
```

## License

MIT. Upstream code is copyright s1dashu; the porting and Reminder integration
are copyright icai. See [LICENSE](LICENSE) and the upstream
[THIRD_PARTY.md](https://github.com/s1dashu/quiet-md/blob/main/THIRD_PARTY.md).
The KaTeX fonts carry their own license (`assets/fonts/katex/LICENSE`).
