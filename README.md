# noto

A lightweight, local-first sticky notes app for **macOS** and **Windows**.

Every note is its own floating desktop window. noto lives in the menu bar / system tray, stays out of your way, and keeps your notes on your machine. There is no account, no sync, and no network requirement.

> **Status:** early development. The core note workflow works; several planned features (listed [below](#roadmap)) are not built yet.

## Features

- **Floating note windows.** Each note is an independent, frameless, rounded window you can drag and resize. Only one window per note.
- **Lives in the tray.** No main window and no Dock icon on macOS. Quit from the tray menu; closing a note never quits the app.
- **Live markdown editing.** Type `**bold**`, `# heading`, `- list`, `- [ ] task`, `> quote`, `` `code` ``, or links and they format as you type. Notes are stored as markdown. Emoji work through the system picker (`Ctrl+Cmd+Space` on macOS, `Win+.` on Windows).
- **Short by design.** A note holds up to 200 visible characters and 10 lines, so it is readable at a glance without scrolling. Input that would exceed the limit is refused, never silently truncated.
- **Colors with readable text.** 11 note colors, including dark ones; the text color switches automatically for contrast. The choice is saved with the note.
- **Automatic saving.** Every change is saved to SQLite in the background while you type, and flushed when you leave the note. The editor never waits on the database.
- **All Notes.** A searchable list of every note. Hidden notes can be brought back one at a time, and whether a note is shown or hidden is remembered across restarts.
- **Recently Deleted.** Deleting a note moves it to a searchable trash window where you can restore it or delete it forever. Items are removed permanently after 30 days. Empty notes are deleted immediately.
- **Remembers where you left them.** Position and size are saved per note and restored when the app starts; all your notes reopen. Positions are stored as percentages of the monitor's usable area, so they survive resolution, scaling, and monitor changes, and a note is always kept on screen.
- **Always on top.** Pin any note above other windows with the pin button, or pin/unpin all open notes from the tray. The setting is saved per note on this device.
- **Global keyboard shortcuts.** Create a note, show/hide all notes, or toggle always-on-top from any app (defaults: `Cmd/Ctrl+Alt+N`, `S`, `T`). Change or turn off each one in the Keyboard Shortcuts window; combinations already taken by the system or another app are refused with an explanation. Saved per device.
- **Launch at login.** Enabled once on the first run of an installed build; toggle it any time from the tray menu.
- **Single instance.** Starting noto again brings the running instance forward instead of opening a second one.

## Tray menu

| Item | What it does |
| --- | --- |
| New Note | Creates a note and opens its window |
| All Notes… | Opens the searchable list of notes; show a hidden note or delete one |
| Show / Hide Notes | Hides or shows all note windows at once (only while notes exist) |
| Always on Top | Keeps all open notes above other windows, or releases them (only while notes exist) |
| Recently Deleted… | Opens the trash: search, restore, delete forever |
| Keyboard Shortcuts… | Opens the shortcuts window: view, change, turn off, or reset |
| Launch at Login | Toggles starting noto when you log in |
| Quit noto | Quits the app |

## Tech stack

| Layer | Technology |
| --- | --- |
| Desktop shell | [Tauri 2](https://tauri.app) (Rust) |
| UI | React 19, TypeScript (strict), Vite, Tailwind CSS 4, shadcn/ui |
| Editor | [Tiptap](https://tiptap.dev) with `@tiptap/markdown` |
| Routing & data | TanStack Router, TanStack Query, Zod |
| Persistence | SQLite via `rusqlite` (bundled) |

## Getting started

### Prerequisites

- [Node.js](https://nodejs.org) and [Yarn](https://yarnpkg.com) (this project uses **yarn only**; do not use npm)
- A recent stable [Rust](https://rustup.rs) toolchain (1.94 or newer)
- Platform dependencies for Tauri: see the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for macOS and Windows

### Run in development

```sh
yarn install
yarn tauri dev
```

The app starts in the tray (menu bar). **Left-click** the icon to create a note instantly; **right-click** it for the menu.

### Checks

```sh
yarn tsc --noEmit                      # TypeScript type check
cd src-tauri && cargo test             # Rust tests
cd src-tauri && cargo clippy           # Rust lints
```

Production bundles are intentionally not part of the normal workflow; build one only when you actually need an installer.

## Where your data lives

Notes are stored in a single SQLite file, `noto.db`, in the app data directory:

- **macOS:** `~/Library/Application Support/com.batuhan.noto/`
- **Windows:** `%APPDATA%\com.batuhan.noto\`

Nothing is sent anywhere. Schema changes are applied through versioned migrations, and an older build refuses to open a database written by a newer one rather than risk damaging it.

## Project structure

```text
src/                          React frontend
├── app/                      Router and providers
├── routes/                   Thin route files (pages): /notes/$noteId, /trash
├── features/
│   ├── notes/                Note window: schemas, api, queries, hooks, organisms
│   └── trash/                Recently Deleted window
└── shared/
    ├── lib/                  Utilities, note colors, editor content limits
    └── ui/                   Atomic Design: atoms, molecules, templates

src-tauri/src/                Rust backend
├── db/                       Connection setup and schema migrations
├── notes/                    Model, repositories (all SQL), use cases, commands
├── windows/                  Native window management (notes, trash)
└── tray/                     Tray icon, menu, lifecycle, launch at login
```

## Architecture in brief

- **Local-first.** SQLite is the single source of truth. The app never depends on the network.
- **Rust owns native and trusted work.** Windows, the tray, and all database access live in Rust. The frontend talks to it only through typed Tauri commands, wrapped in per-feature API functions and TanStack Query. Data coming from Rust is validated with Zod.
- **Layered per feature.** Presentation → application → domain, with SQL confined to repository modules. Platform-specific behavior is isolated behind small modules instead of OS checks scattered around.
- **Atomic Design UI.** Atoms and molecules are presentational and feature-agnostic; features own only data-bound organisms.
- **Small Rust files.** No Rust source file exceeds 200 lines.

The full rules are in [`CLAUDE.md`](CLAUDE.md), [`ARCHITECTURE.md`](ARCHITECTURE.md), and [`.claude/rules/`](.claude/rules).

## Roadmap

Not built yet:

- [ ] A way to reopen a single hidden note
- [ ] Tray icon designed for the menu bar (monochrome template icon)
- [ ] Free-form note colors

## License

No license has been chosen yet.
