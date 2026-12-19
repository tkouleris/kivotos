use crate::commands::{games, groups};
use crate::db::Db;
use crate::error::{AppError, AppResult};
use serde::Serialize;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager, State};

/// Set while an emulator started by Kivotos is running.
#[derive(Default)]
pub struct Running(AtomicBool);

impl Running {
    pub fn is_running(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Payload of the `game-exited` event.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameExited {
    pub game_id: i64,
    pub success: bool,
    /// Exit code, or `None` if the emulator was killed by a signal.
    pub code: Option<i32>,
}

/// Turn a command template into program + arguments, without a shell.
///
/// The template is split like a shell would split it, a leading `~` in each
/// argument becomes the home directory, and `{rom}` is replaced by the ROM
/// path. The ROM path is never split, so spaces, brackets and quotes in it
/// are safe.
pub fn build_args(template: &str, rom_path: &str, home: &Path) -> AppResult<Vec<String>> {
    if !template.contains("{rom}") {
        return Err(AppError::Launch(
            "The group's command doesn't contain {rom}.".into(),
        ));
    }
    let parts = shlex::split(template).ok_or_else(|| {
        AppError::Launch("The group's command has an unclosed quote.".into())
    })?;
    if parts.is_empty() {
        return Err(AppError::Launch("The group's command is empty.".into()));
    }
    Ok(parts
        .into_iter()
        .map(|arg| expand_tilde(&arg, home).replace("{rom}", rom_path))
        .collect())
}

fn expand_tilde(arg: &str, home: &Path) -> String {
    if arg == "~" {
        home.to_string_lossy().into_owned()
    } else if let Some(rest) = arg.strip_prefix("~/") {
        home.join(rest).to_string_lossy().into_owned()
    } else {
        arg.to_string()
    }
}

/// "Zelda (USA) (Rev 1) [!].sfc" -> "Zelda"
pub fn clean_name(path: &str) -> String {
    let p = Path::new(path);
    let stem = p
        .file_stem()
        .or_else(|| p.file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    let mut out = String::with_capacity(stem.len());
    let mut depth = 0usize;
    for c in stem.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(if c == '_' { ' ' } else { c }),
            _ => {}
        }
    }
    let cleaned = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let cleaned = cleaned.trim_end_matches([' ', '-', ',']).to_string();
    if cleaned.is_empty() { stem } else { cleaned }
}

#[tauri::command]
pub fn name_from_filename(path: String) -> String {
    clean_name(&path)
}

#[tauri::command]
pub fn launch_game(
    app: AppHandle,
    db: State<Db>,
    running: State<Running>,
    id: i64,
) -> AppResult<()> {
    if running.0.swap(true, Ordering::SeqCst) {
        return Err(AppError::Launch("A game is already running.".into()));
    }
    let result = start(&app, &db, id);
    if result.is_err() {
        running.0.store(false, Ordering::SeqCst);
    }
    result
}

/// Starts the emulator and a thread that waits for it to exit.
fn start(app: &AppHandle, db: &Db, id: i64) -> AppResult<()> {
    let (game, group) = {
        let conn = db.conn();
        let game = games::get(&conn, id)?;
        let group = groups::get(&conn, game.group_id)?;
        (game, group)
    };

    let args = build_args(&group.command_template, &game.rom_path, &crate::paths::home_dir())?;

    if !Path::new(&game.rom_path).is_file() {
        return Err(AppError::Launch(format!(
            "ROM file not found: {}",
            game.rom_path
        )));
    }

    let mut child = Command::new(&args[0])
        .args(&args[1..])
        .spawn()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => {
                AppError::Launch(format!("Emulator not found: {}", args[0]))
            }
            ErrorKind::PermissionDenied => {
                AppError::Launch(format!("Emulator is not executable: {}", args[0]))
            }
            _ => AppError::Launch(format!("Could not start {}: {e}", args[0])),
        })?;

    let app = app.clone();
    std::thread::spawn(move || {
        let status = child.wait();
        app.state::<Running>().0.store(false, Ordering::SeqCst);
        let (success, code) = match &status {
            Ok(s) => (s.success(), s.code()),
            Err(_) => (false, None),
        };

        let db = app.state::<Db>();
        if let Err(e) = games::record_play(&db.conn(), id) {
            eprintln!("kivotos: could not record play for game {id}: {e}");
        }

        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }

        let _ = app.emit("game-exited", GameExited { game_id: id, success, code });
    });

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = "/home/user";

    fn args(template: &str, rom: &str) -> Vec<String> {
        build_args(template, rom, Path::new(HOME)).unwrap()
    }

    #[test]
    fn rom_with_spaces_stays_one_argument() {
        assert_eq!(
            args("mednafen {rom}", "/roms/Zelda (USA) (Rev 1).sfc"),
            ["mednafen", "/roms/Zelda (USA) (Rev 1).sfc"]
        );
    }

    #[test]
    fn shell_characters_in_rom_are_not_interpreted() {
        let rom = "/roms/a'b\"; rm -rf ~ $(x).sfc";
        assert_eq!(args("emu {rom}", rom), ["emu", rom]);
    }

    #[test]
    fn expands_leading_tilde_and_quotes() {
        assert_eq!(
            args(
                "flatpak run org.libretro.RetroArch -L ~/.config/retroarch/cores/snes9x_libretro.so {rom}",
                "/r.sfc"
            ),
            [
                "flatpak",
                "run",
                "org.libretro.RetroArch",
                "-L",
                "/home/user/.config/retroarch/cores/snes9x_libretro.so",
                "/r.sfc"
            ]
        );
        assert_eq!(
            args("'my emu' --dir=~/x \"{rom}\"", "/r.sfc"),
            ["my emu", "--dir=~/x", "/r.sfc"]
        );
    }

    #[test]
    fn rom_token_inside_an_argument() {
        assert_eq!(args("emu --cart={rom}", "/a b.gb"), ["emu", "--cart=/a b.gb"]);
    }

    #[test]
    fn rejects_bad_templates() {
        let home = Path::new(HOME);
        assert!(build_args("mednafen", "/r", home).is_err());
        assert!(build_args("emu '{rom}", "/r", home).is_err());
    }

    #[test]
    fn cleans_names() {
        assert_eq!(clean_name("/roms/Zelda (USA) [!].sfc"), "Zelda");
        assert_eq!(
            clean_name("Legend of Zelda, The - A Link to the Past (USA) (Rev 1).sfc"),
            "Legend of Zelda, The - A Link to the Past"
        );
        assert_eq!(clean_name("Sonic_the_Hedgehog [b1].md"), "Sonic the Hedgehog");
        assert_eq!(clean_name("(Homebrew).nes"), "(Homebrew)");
        assert_eq!(clean_name("/roms/game"), "game");
    }
}
