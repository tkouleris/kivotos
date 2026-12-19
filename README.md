# Kivotos

An ark for your retro games: a desktop emulator frontend for Linux, built with Tauri 2, Vue 3 and Rust.

Group your games by console, give each group an emulator command, and launch them with boxart, cart images and PDF manuals at hand. Works with mouse, keyboard or a game controller.

## Features

- Groups per console, each with its own emulator command (`{rom}` marks where the ROM path goes); the command runs without a shell
- Boxart, cart image and PDF manual per game, copied into Kivotos's own folder
- Portrait or landscape boxart per group
- Detail panel, search across all groups, sorting by name / last played / most played
- Keyboard shortcuts and game controller support
- Play count and last-played time, recorded when the emulator exits

## Requirements

Ubuntu or another Linux distribution with WebKitGTK 4.1. To build it you also need Node.js, Rust and the [Tauri system dependencies](https://tauri.app/start/prerequisites/#linux):

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev libudev-dev
```

## Development

```bash
npm install
npm run tauri dev
```

## Build

```bash
npm run tauri build
```

The packages are written to `src-tauri/target/release/bundle/`:

- `deb/Kivotos_<version>_amd64.deb`: install with `sudo apt install ./Kivotos_<version>_amd64.deb`
- `appimage/Kivotos_<version>_amd64.AppImage`: `chmod +x` it and run it. It needs FUSE 2 (`libfuse2t64` on Ubuntu); without FUSE, run it with `APPIMAGE_EXTRACT_AND_RUN=1`.

## App icon

The icon's source is `src-tauri/icons/app-icon.svg`. After changing it, regenerate every size with:

```bash
cd src-tauri && npx tauri icon icons/app-icon.svg \
  && rm -rf icons/android icons/ios icons/icon.ico icons/icon.icns icons/Square*Logo.png icons/StoreLogo.png
```

## Where data is kept

- Library database: `~/.local/share/kivotos/kivotos.db`
- Copied images and manuals: `~/.local/share/kivotos/media/`

ROM files are never copied, moved or deleted.

## Licence

[GPL-3.0](LICENSE) © 2026 Thodoris Kouleris
