# Kivotos — an ark for your retro games

A desktop emulator frontend for Linux. Games are grouped by console. Each group has one emulator command, and each game is a ROM path plus a name, boxart, and optionally a cart image and a PDF manual.

Used on a PC with mouse and keyboard. A game controller can also browse the library and start games (see §6). There is no TV mode.

---

## 1. Tech stack

| Layer | Choice | Why |
|---|---|---|
| App shell | **Tauri 2** | Small binary and low RAM, because it uses the system WebKitGTK instead of shipping Chromium. Builds `.deb` and AppImage packages. |
| UI | **Vue 3 + Vite + TypeScript + Pinia** | Familiar. Full CSS control for the look: grids, transitions, blurred backgrounds. |
| Backend | **Rust (Tauri commands)** | Launches emulators, manages files, talks to the DB. Small, well-defined functions. |
| Database | **SQLite** (`rusqlite` or `sqlx`) | One file, no server, easy to back up. |
| Argument splitting | **`shlex`** crate | Turns the command template into safe arguments (see §4). |
| Plugins | `tauri-plugin-dialog`, `tauri-plugin-window-state`, `tauri-plugin-opener` | File pickers, remembering window size and position, opening PDFs with `xdg-open`. |
| PDF manuals | `xdg-open` first, **pdf.js** in-app later (optional) | |

### Alternatives considered
- **Electron + Vue**: easiest, but ships a whole Chromium (150 MB+ RAM).
- **Godot**: great for TV/gamepad UIs, but forms are tedious to build and it means learning GDScript.
- **Slint / iced (pure Rust UI)**: lighter, but a polished look takes much more work than CSS.
- **Qt/QML**: solid (Pegasus uses it), but means learning C++/QML.
- Existing projects that already do this: **ES-DE**, **Pegasus**.

---

## 2. Naming and paths

| What | Value |
|---|---|
| Crate / binary | `kivotos` |
| Tauri identifier | `dev.kouleris.kivotos` |
| Data folder | `~/.local/share/kivotos/` |
| Database | `~/.local/share/kivotos/kivotos.db` |
| Media | `~/.local/share/kivotos/media/{groups,boxart,carts,manuals}/` |
| Config folder | `~/.config/kivotos/` |
| Logo idea | An ark or chest whose lid is shaped like a cartridge |

Images and manuals are **copied** into the media folder when they're added, so they keep working if the originals move. Files get unique names (for example the game ID or a hash plus the extension).

---

## 3. Data model

```sql
CREATE TABLE groups (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    name             TEXT    NOT NULL,
    command_template TEXT    NOT NULL,      -- must contain {rom}
    image_path       TEXT,                  -- console image (or anything you like)
    sort_order       INTEGER NOT NULL DEFAULT 0,
    created_at       TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE games (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    group_id         INTEGER NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
    name             TEXT    NOT NULL,
    rom_path         TEXT    NOT NULL,
    boxart_path      TEXT,
    cart_image_path  TEXT,                  -- optional
    manual_pdf_path  TEXT,                  -- optional
    last_played      TEXT,
    play_count       INTEGER NOT NULL DEFAULT 0,
    created_at       TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX idx_games_group ON games(group_id);
PRAGMA foreign_keys = ON;   -- run on every connection
```

### Example command templates
```
flatpak run org.libretro.RetroArch -L ~/.config/retroarch/cores/snes9x_libretro.so {rom}
mednafen {rom}
dolphin-emu -b -e {rom}
```

---

## 4. Launching a game (the important part)

**Never run the command through a shell** (`sh -c`). Instead:

1. Load the game and its group from the DB.
2. Split `command_template` into arguments with `shlex::split`.
3. Expand a leading `~` in each argument to the home directory.
4. Replace the `{rom}` token with the ROM path. **The path stays one argument**, so names like `Zelda (USA) (Rev 1).sfc` just work and nothing gets interpreted as shell code.
5. Check that the ROM file exists. Return a clear error if it doesn't.
6. `std::process::Command::new(args[0]).args(&args[1..]).spawn()`
7. Wait for the process on a background thread (don't block the UI). When it exits:
   - update `last_played` and `play_count += 1`
   - bring the Kivotos window back to the front
   - emit an event to Vue (`game-exited`) so the UI refreshes

Possible errors to surface in the UI: template has no `{rom}`, emulator not found, ROM missing, emulator exited with an error code.

---

## 5. Rust commands (Tauri API)

```
// groups
list_groups() -> Vec<Group>
create_group(name, command_template, image_src: Option<String>) -> Group
update_group(id, name, command_template, image_src: Option<String>) -> Group
delete_group(id)
reorder_groups(ids: Vec<i64>)

// games
list_games(group_id) -> Vec<Game>
search_games(query) -> Vec<Game>            // across all groups
create_game(group_id, name, rom_path, boxart_src?, cart_src?, manual_src?) -> Game
update_game(id, ...) -> Game
delete_game(id)

// actions
launch_game(id)
open_manual(id)                              // xdg-open via tauri-plugin-opener
name_from_filename(path) -> String           // "Zelda (USA) [!].sfc" -> "Zelda"
```

`*_src` = the original file chosen by the user. The backend copies it into `media/` and stores the new path.

Images are shown in Vue with `convertFileSrc(path)` (enable the asset protocol in `tauri.conf.json` and scope it to `~/.local/share/kivotos/media/**`).

---

## 6. UI layout (desktop)

```
┌───────────────────────────────────────────────────────────────┐
│  [Search all games…]                       Sort: Name ▾  [⊞ size]│
├──────────────┬────────────────────────────────────┬───────────┤
│ [img] SNES   │  ┌────┐ ┌────┐ ┌────┐ ┌────┐        │  BOXART   │
│ [img] Mega D │  │box │ │box │ │box │ │box │        │           │
│ [img] PS1    │  └────┘ └────┘ └────┘ └────┘        │  [cart]   │
│              │  Name    Name   Name   Name         │  Name     │
│              │  ┌────┐ ┌────┐ ┌────┐               │  Last play│
│ + Add group  │  │box │ │box │ │box │               │  [Manual] │
│              │  └────┘ └────┘ └────┘               │  [ PLAY ] │
└──────────────┴────────────────────────────────────┴───────────┘
   sidebar            boxart grid                     detail panel
```

- **Sidebar:** groups with their console image. Right-click to edit, delete or change the command. Drag to reorder.
- **Grid:** boxart covers of the selected group, with a size slider.
- **Detail panel:** large boxart, cart image, manual button, last played, play count, big **Play** button.
- **Top bar:** global search, sort by name / last played / most played.

### Desktop features
- **Drag and drop** ROM files onto a sidebar group to add them. The name is pre-filled from the file name with `(USA)`, `[!]` etc. removed.
- **File pickers** (`tauri-plugin-dialog`) filtered by extension: ROMs, images (`png`, `jpg`, `webp`), `pdf`.
- **Keyboard shortcuts:** `Enter` play, `Ctrl+F` search, arrow keys move in the grid, `Delete` remove (with confirmation).
- **Window state** remembered between launches.
- **Controller** (read in Rust with `gilrs`, because the system WebKitGTK has no Gamepad API): D-pad or left stick moves in the grid, `A` play, `B` back / clear search / close dialog, `Y` manual, `LB`/`RB` previous/next group. Ignored while a game is running or when Kivotos isn't the focused window.
- Placeholder art when a game has no boxart (for example the group image, blurred, with the game name on it).

---

## 7. Build order

1. **Setup**: create the project and check it runs (§8).
2. **Rust: database**: open or create the DB in the data folder, run the schema, write the CRUD commands for groups and games.
3. **Rust: launcher**: `launch_game` as in §4. Test it from the Vue devtools console before any UI exists.
4. **Vue: skeleton**: sidebar + grid with plain placeholder cards + add/edit forms. Goal: add a group, add a game, press Play, and the game runs.
5. **Media**: copy images and manuals into `media/` and display them.
6. **Polish**: detail panel, search, sorting, drag and drop, shortcuts, transitions, placeholder art.
7. **Packaging**: `npm run tauri build` → `.deb` / AppImage, plus app icon.

### Later ideas
- In-app manual reader with pdf.js
- Fetch boxart automatically (libretro-thumbnails, ScreenScraper, TheGamesDB)
- Import a whole folder of ROMs into a group at once
- Favourites, "recently played" row
- Export/import the library (DB + media) as a backup

---

## 8. Getting started (Ubuntu)

System dependencies for Tauri 2:
```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

Rust (if not installed):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Create the project (choose **Vue** + **TypeScript**, package manager **npm**):
```bash
npm create tauri-app@latest kivotos
cd kivotos
npm install
npm run tauri dev
```

Add the Rust crates (inside `src-tauri/`):
```bash
cargo add rusqlite --features bundled
cargo add shlex serde --features serde/derive
cargo add serde_json dirs
cargo add tauri-plugin-dialog tauri-plugin-window-state tauri-plugin-opener
```

Front-end packages:
```bash
npm install pinia @tauri-apps/plugin-dialog @tauri-apps/plugin-opener @tauri-apps/plugin-window-state
```

Set the identifier in `src-tauri/tauri.conf.json`:
```json
"identifier": "dev.kouleris.kivotos"
```
