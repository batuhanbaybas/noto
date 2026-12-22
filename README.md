# noto

A lightweight, local-first sticky notes app for **macOS** and **Windows**.

Every note is its own floating desktop window. noto lives in the menu bar / system tray, stays out of your way, and keeps your notes on your machine. There is no account, no sync, and no network requirement.

> **Status:** early development. The core note workflow works; several planned features (listed [below](#roadmap)) are not built yet. Global keyboard shortcuts were removed and will be redesigned.

## Features

- **Floating note windows.** Each note is an independent, frameless, rounded window you can drag and resize. Only one window per note.
- **Lives in the tray.** No Dock icon on macOS. Quit from the tray menu; closing a note or the main window never quits the app.
- **Live markdown editing.** Type `**bold**`, `# heading`, `- list`, `- [ ] task`, `> quote`, `` `code` ``, or links and they format as you type. Notes are stored as markdown. Emoji work through the system picker (`Ctrl+Cmd+Space` on macOS, `Win+.` on Windows).
- **Short by design.** A note holds up to 200 visible characters and 10 lines, so it is readable at a glance without scrolling. Input that would exceed the limit is refused, never silently truncated.
- **Colors with readable text.** 11 note colors, including dark ones; the text color switches automatically for contrast. The choice is saved with the note.
- **Automatic saving.** Every change is saved to SQLite in the background while you type, and flushed when you leave the note. The editor never waits on the database.
- **One main window.** All Notes, Recently Deleted, and Settings are pages of a single window with a sidebar, so you switch between them without opening more windows. Opening one from the tray or the floating button while the window is open just changes its page.
- **All Notes.** A searchable list of every note. Hidden notes can be brought back one at a time, and whether a note is shown or hidden is remembered across restarts.
- **Recently Deleted.** Deleting a note moves it to a searchable trash page where you can restore it or delete it forever. Items are removed permanently after 30 days. Empty notes are deleted immediately.
- **Remembers where you left them.** Position and size are saved per note and restored when the app starts; all your notes reopen. Positions are stored as percentages of the monitor's usable area, so they survive resolution, scaling, and monitor changes, and a note is always kept on screen.
- **Always on top.** Pin any note above other windows with the pin button, or pin/unpin all open notes from the tray. The setting is saved per note on this device.
- **Floating button.** A small always-on-top button in a screen corner of your choice. It fades to a low opacity when idle so it hides as little as possible, and fans out a radial menu on click (new note, all notes, show/hide notes, recently deleted). Hover for a short hint; right-click to hide it for one minute if it covers something. Turn it on or off from the tray or Settings; if it is tucked away, either one brings it back right away.
- **Settings.** Choose the floating button's corner, color (or match the theme), idle and hover opacity, and which actions appear in its menu and in what order (drag to reorder). If every action is turned off, the button creates a new note directly. Light/dark theme is set here too. Saved per device.
- **Launch at login.** Enabled once on the first run of an installed build; toggle it any time from the tray menu.
- **Single instance.** Starting noto again brings the running instance forward instead of opening a second one.

## Tray menu

| Item | What it does |
| --- | --- |
| New Note | Creates a note and opens its window |
| All Notes… | Opens the searchable list of notes; show a hidden note or delete one |
| Floating Button | Turns the floating button on or off; if it is tucked away, brings it back |
| Show / Hide Notes | Hides or shows all note windows at once (only while notes exist) |
| Always on Top | Keeps all open notes above other windows, or releases them (only while notes exist) |
| Recently Deleted… | Opens the trash: search, restore, delete forever |
| Settings… | Opens the settings: floating button corner, color, opacity, and actions |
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

## Download and install

Installers for macOS, Windows, and Linux are attached to each [GitHub release](https://github.com/batuhanbaybas/noto/releases). Pick the file for your system:

| System | File |
| --- | --- |
| macOS, Apple Silicon (M1 or newer) | `noto_<version>_aarch64.dmg` |
| macOS, Intel | `noto_<version>_x64.dmg` |
| Windows | `noto_<version>_x64-setup.exe` (or the `.msi`) |
| Linux | `.deb` (Debian/Ubuntu), `.rpm` (Fedora), or `.AppImage` (any distribution) |

Not sure which Mac you have? Apple menu → **About This Mac**. "Chip: Apple M…" means Apple Silicon; "Processor: Intel…" means Intel.

### Install with Homebrew (macOS)

```sh
brew install --cask batuhanbaybas/tap/noto-notes
```

The cask is called `noto-notes` because `noto` in Homebrew is a different app. The first launch still needs the step below. The tap lives in [homebrew-tap](https://github.com/batuhanbaybas/homebrew-tap).

### Opening noto on macOS (not notarized)

noto is not signed with an Apple Developer ID and is not notarized, because that requires a paid Apple developer account. macOS therefore treats it as an app from an unidentified developer and blocks the first launch. This is expected, not a sign that the file is broken or unsafe. You only need to do the steps below **once**.

1. Open the downloaded `.dmg` and drag **noto** into the **Applications** folder. Eject the disk image afterwards.
2. Open **Applications** and double-click **noto**. macOS shows a message such as *"noto" cannot be opened because Apple cannot check it for malicious software* (or, on some systems, *"noto" is damaged and can't be opened*). Click **Done** (not "Move to Trash").
3. Open **System Settings → Privacy & Security** and scroll down to the **Security** section. You will see *"noto" was blocked to protect your Mac*. Click **Open Anyway**, then confirm with your password or Touch ID, and click **Open** in the final dialog.
4. From now on noto opens normally. It appears in the menu bar (there is no Dock icon).

On macOS 14 and older you can instead **right-click (or Control-click) noto in Applications → Open → Open**. On macOS 15 and newer, Apple removed that shortcut, so use System Settings as above.

**If macOS says the app is "damaged" and there is no "Open Anyway" button**, remove the quarantine flag that browsers put on downloaded files. Open **Terminal** and run:

```sh
xattr -cr /Applications/noto.app
```

Then open noto again. This only clears the "downloaded from the internet" mark on this one app.

Only do this for files you downloaded from this repository's releases page.

### Windows and Linux

- **Windows:** the installer is not code-signed, so SmartScreen may show *Windows protected your PC*. Click **More info → Run anyway**.
- **Linux:** for the `.AppImage`, make it executable first (`chmod +x noto_*.AppImage`) and run it. The tray icon needs an AppIndicator-capable desktop (GNOME needs the "AppIndicator" extension). Window behavior such as always-on-top and the floating button depends on your window manager; on Wayland it may be limited.

### Publishing a release (maintainers)

Releases are built by GitHub Actions (`.github/workflows/release.yml`), not on a developer machine. Set the same new version in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`, commit, then push a tag:

```sh
git tag v0.1.1
git push origin v0.1.1
```

The workflow builds all platforms and attaches the installers to a release for that tag.

The workflow then points the Homebrew cask in [homebrew-tap](https://github.com/batuhanbaybas/homebrew-tap) at the new release (`scripts/update-cask.sh`). This needs the `HOMEBREW_TAP_TOKEN` repository secret: a fine-grained personal access token limited to `homebrew-tap` with **Contents: Read and write**.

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

The app starts in the tray (menu bar). Click its icon and choose **New Note**.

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
├── routes/                   Thin route files (pages): /notes/$noteId, /_app (main window pages)
├── features/
│   ├── notes/                Note window and All Notes page
│   ├── trash/                Recently Deleted page
│   ├── fab/                  Floating button and its hint window
│   └── settings/             Settings page and theme
└── shared/
    ├── lib/                  Utilities, note colors, editor content limits
    └── ui/                   Atomic Design: atoms, molecules, organisms, templates

src-tauri/src/                Rust backend
├── db/                       Connection setup and schema migrations
├── notes/                    Model, repositories (all SQL), use cases, commands
├── fab/                      Floating button: settings, placement, windows, actions
├── windows/                  Native window management (note windows, main window)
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

- [ ] Redesigned global keyboard shortcuts
- [ ] Choose which monitor the floating button lives on
- [ ] Tray icon designed for the menu bar (monochrome template icon)
- [ ] Free-form note colors

## License

No license has been chosen yet.
