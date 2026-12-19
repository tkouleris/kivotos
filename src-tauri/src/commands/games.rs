use crate::db::Db;
use crate::error::{AppError, AppResult};
use crate::models::Game;
use rusqlite::{params, Connection, OptionalExtension, Row};
use tauri::State;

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

pub fn create(conn: &Connection, group_id: i64, name: &str, rom_path: &str) -> AppResult<Game> {
    let (name, rom) = validate(name, rom_path)?;
    crate::commands::groups::get(conn, group_id)?;
    conn.execute(
        "INSERT INTO games (group_id, name, rom_path) VALUES (?1, ?2, ?3)",
        params![group_id, name, rom],
    )?;
    get(conn, conn.last_insert_rowid())
}

pub fn update(
    conn: &Connection,
    id: i64,
    group_id: i64,
    name: &str,
    rom_path: &str,
) -> AppResult<Game> {
    let (name, rom) = validate(name, rom_path)?;
    crate::commands::groups::get(conn, group_id)?;
    let changed = conn.execute(
        "UPDATE games SET group_id = ?1, name = ?2, rom_path = ?3 WHERE id = ?4",
        params![group_id, name, rom, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Game {id} not found.")));
    }
    get(conn, id)
}

pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    conn.execute("DELETE FROM games WHERE id = ?1", [id])?;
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
pub fn create_game(db: State<Db>, group_id: i64, name: String, rom_path: String) -> AppResult<Game> {
    create(&db.conn(), group_id, &name, &rom_path)
}

#[tauri::command]
pub fn update_game(
    db: State<Db>,
    id: i64,
    group_id: i64,
    name: String,
    rom_path: String,
) -> AppResult<Game> {
    update(&db.conn(), id, group_id, &name, &rom_path)
}

#[tauri::command]
pub fn delete_game(db: State<Db>, id: i64) -> AppResult<()> {
    delete(&db.conn(), id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::groups;
    use crate::db::open_in_memory;

    #[test]
    fn crud_and_cascade() {
        let conn = open_in_memory().unwrap();
        let g = groups::create(&conn, "SNES", "x {rom}").unwrap();
        let zelda = create(&conn, g.id, "Zelda", "/roms/zelda.sfc").unwrap();
        let _mario = create(&conn, g.id, "mario", "/roms/mario.sfc").unwrap();
        let names: Vec<_> = list(&conn, g.id).unwrap().into_iter().map(|g| g.name).collect();
        assert_eq!(names, ["mario", "Zelda"]);

        let zelda = update(&conn, zelda.id, g.id, "Zelda 3", "/roms/z3.sfc").unwrap();
        assert_eq!(zelda.rom_path, "/roms/z3.sfc");

        record_play(&conn, zelda.id).unwrap();
        let zelda = get(&conn, zelda.id).unwrap();
        assert_eq!(zelda.play_count, 1);
        assert!(zelda.last_played.is_some());

        groups::delete(&conn, g.id).unwrap();
        assert!(list(&conn, g.id).unwrap().is_empty());
    }

    #[test]
    fn rejects_unknown_group_and_empty_fields() {
        let conn = open_in_memory().unwrap();
        assert!(create(&conn, 42, "Zelda", "/z.sfc").is_err());
        let g = groups::create(&conn, "SNES", "x {rom}").unwrap();
        assert!(create(&conn, g.id, " ", "/z.sfc").is_err());
        assert!(create(&conn, g.id, "Zelda", "").is_err());
    }

    #[test]
    fn search_is_case_insensitive_and_escapes_wildcards() {
        let conn = open_in_memory().unwrap();
        let g = groups::create(&conn, "SNES", "x {rom}").unwrap();
        create(&conn, g.id, "Super Mario World", "/a").unwrap();
        create(&conn, g.id, "100% Zelda", "/b").unwrap();
        assert_eq!(search(&conn, "mario").unwrap().len(), 1);
        assert_eq!(search(&conn, "%").unwrap()[0].name, "100% Zelda");
        assert_eq!(search(&conn, "_").unwrap().len(), 0);
    }
}
