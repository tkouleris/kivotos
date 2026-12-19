# Kivotos

An ark for your retro games: a desktop emulator frontend for Linux, built with Tauri 2, Vue 3 and Rust.

See [docs/kivotos-plan.md](docs/kivotos-plan.md) for the design.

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
cd src-tauri && npx tauri icon icons/app-icon.svg && rm -rf icons/android icons/ios
```

## Where data is kept

- Library database: `~/.local/share/kivotos/kivotos.db`
- Copied images and manuals: `~/.local/share/kivotos/media/`

ROM files are never copied, moved or deleted.
