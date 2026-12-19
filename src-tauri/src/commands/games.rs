use crate::db::Db;
use crate::error::{AppError, AppResult};
use crate::models::Game;
use crate::media::{Kind, MediaInput, MediaTxn};
use crate::paths::media_dir;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Deserialize;
use std::path::Path;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

const COLUMNS: &str = "id, group_id, name, rom_path, boxart_path, cart_image_path, \
                       manual_pdf_path, last_played, play_count, created_at";

fn from_row(r: &Row) -> rusqlite::Result<Game> {
    Ok(Game {
        id: r.get(0)?,
        group_id: r.get(1)?,
        name: r.get(2)?,
        rom_path: r.get(3)?,
        boxart_path: r.get(4)?,
        cart_image_path: r.get(5)?,
        manual_pdf_path: r.get(6)?,
        last_played: r.get(7)?,
        play_count: r.get(8)?,
        created_at: r.get(9)?,
    })
}

fn validate(name: &str, rom_path: &str) -> AppResult<(String, String)> {
    let name = name.trim();
    let rom = rom_path.trim();
    if name.is_empty() {
        return Err(AppError::Invalid("The game needs a name.".into()));
    }
    if rom.is_empty() {
        return Err(AppError::Invalid("The game needs a ROM file.".into()));
    }
    Ok((name.to_string(), rom.to_string()))
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Game> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM games WHERE id = ?1"),
        [id],
        from_row,
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound(format!("Game {id} not found.")))
}

pub fn list(conn: &Connection, group_id: i64) -> AppResult<Vec<Game>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM games WHERE group_id = ?1 ORDER BY name COLLATE NOCASE, id"
    ))?;
    let rows = stmt.query_map([group_id], from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Case-insensitive substring match on the name, across all groups.
pub fn search(conn: &Connection, query: &str) -> AppResult<Vec<Game>> {
    let escaped = query
        .trim()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM games WHERE name LIKE ?1 ESCAPE '\\'
         ORDER BY name COLLATE NOCASE, id"
    ))?;
    let rows = stmt.query_map([format!("%{escaped}%")], from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Changes to the three media fields of a game.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GameMedia {
    pub boxart: MediaInput,
    pub cart: MediaInput,
    pub manual: MediaInput,
}

/// Applies `changes` to the media of game `id` and stores the new paths.
fn save_media(
    conn: &Connection,
    media: &mut MediaTxn,
    id: i64,
    current: Option<&Game>,
    changes: &GameMedia,
) -> AppResult<()> {
    let cur = |f: fn(&Game) -> &Option<String>| current.and_then(|g| f(g).clone());
    let boxart = media.apply(Kind::Boxart, id, cur(|g| &g.boxart_path), &changes.boxart)?;
    let cart = media.apply(Kind::Cart, id, cur(|g| &g.cart_image_path), &changes.cart)?;
    let manual = media.apply(Kind::Manual, id, cur(|g| &g.manual_pdf_path), &changes.manual)?;
    conn.execute(
        "UPDATE games SET boxart_path = ?1, cart_image_path = ?2, manual_pdf_path = ?3
         WHERE id = ?4",
        params![boxart, cart, manual, id],
    )?;
    Ok(())
}

pub fn create(
    conn: &Connection,
    root: &Path,
    group_id: i64,
    name: &str,
    rom_path: &str,
    changes: &GameMedia,
) -> AppResult<Game> {
    let (name, rom) = validate(name, rom_path)?;
    crate::commands::groups::get(conn, group_id)?;
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO games (group_id, name, rom_path) VALUES (?1, ?2, ?3)",
        params![group_id, name, rom],
    )?;
    let id = tx.last_insert_rowid();
    let mut media = MediaTxn::new(root);
    save_media(&tx, &mut media, id, None, changes)?;
    tx.commit()?;
    media.commit();
    get(conn, id)
}

pub fn update(
    conn: &Connection,
    root: &Path,
    id: i64,
    group_id: i64,
    name: &str,
    rom_path: &str,
    changes: &GameMedia,
) -> AppResult<Game> {
    let (name, rom) = validate(name, rom_path)?;
    crate::commands::groups::get(conn, group_id)?;
    let current = get(conn, id)?;
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "UPDATE games SET group_id = ?1, name = ?2, rom_path = ?3 WHERE id = ?4",
        params![group_id, name, rom, id],
    )?;
    let mut media = MediaTxn::new(root);
    save_media(&tx, &mut media, id, Some(&current), changes)?;
    tx.commit()?;
    media.commit();
    get(conn, id)
}

/// Removes the game from the library and deletes its copied media.
/// The ROM file is never touched.
pub fn delete(conn: &Connection, root: &Path, id: i64) -> AppResult<()> {
    let game = get(conn, id)?;
    let mut media = MediaTxn::new(root);
    media.discard(game.boxart_path);
    media.discard(game.cart_image_path);
    media.discard(game.manual_pdf_path);
    conn.execute("DELETE FROM games WHERE id = ?1", [id])?;
    media.commit();
    Ok(())
}

/// Called when the emulator exits.
pub fn record_play(conn: &Connection, id: i64) -> AppResult<()> {
    conn.execute(
        "UPDATE games SET last_played = datetime('now'), play_count = play_count + 1
         WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

// ---- Tauri commands ----

#[tauri::command]
pub fn list_games(db: State<Db>, group_id: i64) -> AppResult<Vec<Game>> {
    list(&db.conn(), group_id)
}

#[tauri::command]
pub fn search_games(db: State<Db>, query: String) -> AppResult<Vec<Game>> {
    search(&db.conn(), &query)
}

#[tauri::command]
pub fn create_game(
    db: State<Db>,
    group_id: i64,
    name: String,
    rom_path: String,
    media: GameMedia,
) -> AppResult<Game> {
    create(&db.conn(), &media_dir(), group_id, &name, &rom_path, &media)
}

#[tauri::command]
pub fn update_game(
    db: State<Db>,
    id: i64,
    group_id: i64,
    name: String,
    rom_path: String,
    media: GameMedia,
) -> AppResult<Game> {
    update(&db.conn(), &media_dir(), id, group_id, &name, &rom_path, &media)
}

#[tauri::command]
pub fn delete_game(db: State<Db>, id: i64) -> AppResult<()> {
    delete(&db.conn(), &media_dir(), id)
}

/// Opens the game's PDF manual in the default viewer.
#[tauri::command]
pub fn open_manual(app: AppHandle, db: State<Db>, id: i64) -> AppResult<()> {
    let game = get(&db.conn(), id)?;
    let path = game
        .manual_pdf_path
        .ok_or_else(|| AppError::NotFound(format!("{} has no manual.", game.name)))?;
    if !Path::new(&path).is_file() {
        return Err(AppError::NotFound(format!("Manual file not found: {path}")));
    }
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| AppError::Launch(format!("Could not open the manual: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::groups;
    use crate::db::open_in_memory;
    use crate::media::test_util::{file, temp_dir};

    const NONE: &GameMedia = &GameMedia {
        boxart: MediaInput::Keep,
        cart: MediaInput::Keep,
        manual: MediaInput::Keep,
    };

    fn root() -> &'static Path {
        Path::new("/nonexistent")
    }

    fn group(conn: &Connection) -> i64 {
        groups::create(conn, root(), "SNES", "x {rom}", Default::default(), &MediaInput::Keep).unwrap().id
    }

    #[test]
    fn crud_and_cascade() {
        let conn = open_in_memory().unwrap();
        let g = group(&conn);
        let zelda = create(&conn, root(), g, "Zelda", "/roms/zelda.sfc", NONE).unwrap();
        let _mario = create(&conn, root(), g, "mario", "/roms/mario.sfc", NONE).unwrap();
        let names: Vec<_> = list(&conn, g).unwrap().into_iter().map(|g| g.name).collect();
        assert_eq!(names, ["mario", "Zelda"]);

        let zelda = update(&conn, root(), zelda.id, g, "Zelda 3", "/roms/z3.sfc", NONE).unwrap();
        assert_eq!(zelda.rom_path, "/roms/z3.sfc");

        record_play(&conn, zelda.id).unwrap();
        let zelda = get(&conn, zelda.id).unwrap();
        assert_eq!(zelda.play_count, 1);
        assert!(zelda.last_played.is_some());

        groups::delete(&conn, root(), g).unwrap();
        assert!(list(&conn, g).unwrap().is_empty());
    }

    #[test]
    fn rejects_unknown_group_and_empty_fields() {
        let conn = open_in_memory().unwrap();
        assert!(create(&conn, root(), 42, "Zelda", "/z.sfc", NONE).is_err());
        let g = group(&conn);
        assert!(create(&conn, root(), g, " ", "/z.sfc", NONE).is_err());
        assert!(create(&conn, root(), g, "Zelda", "", NONE).is_err());
    }

    #[test]
    fn media_lifecycle() {
        let conn = open_in_memory().unwrap();
        let tmp = temp_dir("game-media");
        let root = tmp.join("media");
        let g = group(&conn);
        let set = |name: &str| MediaInput::Set { path: file(&tmp, name) };

        let game = create(&conn, &root, g, "Zelda", "/z.sfc", &GameMedia {
            boxart: set("box.jpg"),
            cart: set("cart.webp"),
            manual: set("manual.pdf"),
        }).unwrap();
        let boxart = game.boxart_path.clone().unwrap();
        let cart = game.cart_image_path.clone().unwrap();
        let manual = game.manual_pdf_path.clone().unwrap();
        for p in [&boxart, &cart, &manual] {
            assert!(Path::new(p).is_file());
        }

        // A failing change (bad manual) leaves the game and its files as they were.
        let bad = GameMedia { boxart: set("box2.png"), manual: set("notes.txt"), ..Default::default() };
        assert!(update(&conn, &root, game.id, g, "Zelda", "/z.sfc", &bad).is_err());
        assert_eq!(get(&conn, game.id).unwrap(), game);
        assert!(Path::new(&boxart).is_file());
        assert_eq!(std::fs::read_dir(root.join("boxart")).unwrap().count(), 1);

        // Clear the cart, keep the rest.
        let game = update(&conn, &root, game.id, g, "Zelda", "/z.sfc", &GameMedia {
            cart: MediaInput::Clear,
            ..Default::default()
        }).unwrap();
        assert_eq!(game.cart_image_path, None);
        assert!(!Path::new(&cart).exists());
        assert!(Path::new(&boxart).is_file());

        delete(&conn, &root, game.id).unwrap();
        assert!(!Path::new(&boxart).exists());
        assert!(!Path::new(&manual).exists());
    }

    #[test]
    fn search_is_case_insensitive_and_escapes_wildcards() {
        let conn = open_in_memory().unwrap();
        let g = group(&conn);
        create(&conn, root(), g, "Super Mario World", "/a", NONE).unwrap();
        create(&conn, root(), g, "100% Zelda", "/b", NONE).unwrap();
        assert_eq!(search(&conn, "mario").unwrap().len(), 1);
        assert_eq!(search(&conn, "%").unwrap()[0].name, "100% Zelda");
        assert_eq!(search(&conn, "_").unwrap().len(), 0);
    }
}
