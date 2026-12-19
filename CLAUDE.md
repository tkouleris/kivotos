# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Kivotos is a Linux desktop emulator frontend: Tauri 2 (Rust backend in `src-tauri/`) with a Vue 3 + Pinia + TypeScript frontend (`src/`). Groups are consoles, each with an emulator command template; games belong to a group.

## Commands

```bash
npm install
npm run tauri dev           # run the app (starts Vite on :1420 + the Rust backend)
npm run tauri build         # .deb and AppImage in src-tauri/target/release/bundle/
npm run build               # frontend only: vue-tsc type check + vite build

cd src-tauri && cargo test                      # all Rust tests
cd src-tauri && cargo test launcher::tests      # one module
cd src-tauri && cargo test rom_with_spaces      # one test by name
```

There are no frontend tests and no lint config; `npm run build` (vue-tsc) is the type check. Building needs the WebKitGTK 4.1 / Tauri system packages listed in README.md.

## Architecture

**Backend (`src-tauri/src/`)**
- `lib.rs` wires everything: registers plugins (opener, dialog, window-state), manages state (`db::Db`, `launcher::Running`, `gamepad::Connected`), spawns the gamepad thread, allows the asset protocol only on the media dir, and lists every `#[tauri::command]` in `generate_handler!`. A new command must be added there and in `src/api.ts`.
- `commands/games.rs`, `commands/groups.rs`: each has plain functions taking `&Connection` (`get`, `list`, `create`, …) that hold the logic and are unit-tested, plus thin `#[tauri::command]` wrappers that lock `State<Db>` and call them. Keep that split.
- `db.rs`: a single `Mutex<Connection>`. Schema lives in the `MIGRATIONS` array, versioned by `PRAGMA user_version` — **only append new migrations, never edit existing ones**. Tests use `db::open_in_memory()`.
- `error.rs`: `AppError` serializes to a plain message string; the frontend shows it via `errorMessage()` and the store's `attempt()` banner.
- `media.rs`: user-picked boxart/cart/group images and PDF manuals are copied into `~/.local/share/kivotos/media/<kind>/`. Frontend sends a `MediaInput` (`keep` / `clear` / `set {path}`) per field. `MediaTxn` deletes newly copied files if the DB save fails and removes replaced files only after commit; `remove` refuses paths outside the media root. ROM files are never copied, moved or deleted.
- `commands/launcher.rs`: `build_args` turns the group's command template into argv **without a shell** (shlex split, `~` expansion, `{rom}` substituted after splitting so the ROM path is always one argument). Only one game may run at a time (`Running` atomic). A waiter thread records the play, refocuses the window, and emits `game-exited`.
- `gamepad.rs`: gilrs thread that maps controller input to `Action`s and emits `gamepad` events; ignored while a game runs or the window is unfocused.
- `paths.rs`: data dir `~/.local/share/kivotos/` (DB `kivotos.db`, `media/`).

**Frontend (`src/`)**
- `api.ts`: the only place that calls `invoke`; argument names are camelCase and Tauri maps them to the Rust snake_case params. `mediaUrl()` converts stored media paths with `convertFileSrc`.
- `types.ts` mirrors the Rust `models.rs` structs (serde `camelCase`).
- `stores/library.ts`: the single Pinia store — groups, games, selection, search, sorting, running game, and UI prefs persisted in `localStorage` (`kivotos.*` keys). Listens for `game-exited`.
- `App.vue` handles keyboard shortcuts and the `gamepad` event stream; components under `src/components/` are the sidebar, grid, detail panel and dialogs.

## Conventions

- Never add Claude/AI co-author or attribution lines to commits or PRs in this repo.
