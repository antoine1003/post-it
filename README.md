# StickyBookmark

**Fully portable** desktop sticky notes for Windows that tuck away on the right edge of your screen like **bookmarks**.

A lightweight app (Tauri + React): a single `.exe`, no installer, nothing written to `AppData` or the registry.

## Features

- **Independent notes**: one borderless, transparent window per note, movable and resizable. Position and size are restored on the next launch.
- **Live Markdown editor** (TipTap): headings, bold, italic, lists, code blocks and **clickable checkboxes** (`- [ ]`).
- **Colors**: six themes (yellow, blue, green, pink, purple, slate), with a light or dark variant following the Windows theme.
- **Projects and tags**: attach a note to a project (or none), created on the fly, and add labels (`#Urgent`, `#Idea`…).
- **Bookmark mode**: the note docks to the right edge of the screen, leaving only a colored tab visible. It slides out on hover (or click) and retracts when the mouse leaves, unless you are typing or the note is pinned.
- **System tray**: the app keeps running in the notification area when you close a note.
- **Autosave**: 500 ms after every change.

## Installation

1. Download the latest `StickyBookmark-vX.Y.Z-windows-x64.zip` from the [Releases](../../releases).
2. Unzip it anywhere (USB stick, synced folder…).
3. Run `StickyBookmark.exe`.

**Requirements:** Windows 10/11 with [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) (already included in Windows 11).

> The executable is not code-signed, so Windows SmartScreen may show a warning on first launch ("More info" → "Run anyway"). Each release ships a `.sha256` file so you can verify the zip's integrity.

## Usage

### Tray icon

| Action | Effect |
| --- | --- |
| Left click | Show / hide all notes |
| Right click → **New note** | Create a note (in the filtered project, if any) |
| Right click → **Filter by project** | All notes, No project, or a specific project |
| Right click → **Show / Hide all** | Same as left click |
| Right click → **Retract all notes as bookmarks** | Dock every open note to the right edge |
| Right click → **Quit** | Close the application |

> The tray menu labels are currently in French (`Nouvelle note`, `Filtrer par projet`, …), as is the rest of the UI.

### Note title bar

From left to right: the color dots, then **pin** (keep on top; on a docked note, keep it open), **bookmark** (dock to / undock from the right edge), **delete** (click twice to confirm) and **hide**.

## Your data

Everything is stored next to the executable, in a `data/` folder created automatically:

```
StickyBookmark.exe
data/
├── notes/        # one note = one .md file
├── config.json   # project list, active filter
├── windows.json  # note positions and sizes
└── webview/      # WebView2 profile (UI cache)
```

To back up or move your notes, just copy the folder. Each note is a readable Markdown file with a YAML header:

```markdown
---
id: 3f2a9c…
title: Groceries
project: Personal
labels:
- Urgent
color: yellow
pinned: false
docked_edge: false
updated_at: 2026-12-13T20:37:59.669Z
---

- [x] Bread
- [ ] Milk
```

## Development

Requirements: [Node.js](https://nodejs.org/) 22+, stable [Rust](https://rustup.rs/) and the [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/).

```powershell
npm install
npm run tauri dev
```

In development, the `data/` folder lives next to the debug executable, in `src-tauri/target/debug/`.

```powershell
npm run build                                        # strict TypeScript + Vite build
cargo test --manifest-path src-tauri/Cargo.toml      # backend tests
npx tauri build --no-bundle                          # portable release executable
```

### Architecture

| Folder | Role |
| --- | --- |
| `src/` | React 19 + TypeScript + Tailwind frontend, Zustand state, TipTap editor |
| `src-tauri/src/note.rs` | Note model, YAML frontmatter read / write |
| `src-tauri/src/storage.rs` | Portable storage in `./data/`, atomic writes |
| `src-tauri/src/windows.rs` | One window per note, project filter |
| `src-tauri/src/tray.rs` | Tray icon and menu |
| `src-tauri/src/dock.rs` | Bookmark mode: positioning, animation |
| `src-tauri/src/geometry.rs` | Remembering window positions and sizes |

### Publishing a release

A push to `master` automatically publishes a release **if that version has not been released yet**. To ship a new version:

```powershell
npm run bump -- 0.2.0
git add -A
git commit -m "Release 0.2.0"
git push
```

`npm run bump` updates `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.lock` (all versions must match, otherwise the release workflow fails).

## License

To be defined.
