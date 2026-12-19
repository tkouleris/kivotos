use crate::error::AppResult;
use rusqlite::Connection;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

/// Shared connection, stored in Tauri state.
pub struct Db(Mutex<Connection>);

impl Db {
    pub fn new(conn: Connection) -> Self {
        Db(Mutex::new(conn))
    }

    pub fn conn(&self) -> MutexGuard<'_, Connection> {
        // A panic while holding the lock leaves the connection usable.
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Schema migrations, applied in order. `PRAGMA user_version` records how
/// many have run. Only ever append to this list.
const MIGRATIONS: &[&str] = &[
    // 1: initial schema
    "CREATE TABLE groups (
        id               INTEGER PRIMARY KEY AUTOINCREMENT,
        name             TEXT    NOT NULL,
        command_template TEXT    NOT NULL,
        image_path       TEXT,
        sort_order       INTEGER NOT NULL DEFAULT 0,
        created_at       TEXT    NOT NULL DEFAULT (datetime('now'))
    );
    CREATE TABLE games (
        id               INTEGER PRIMARY KEY AUTOINCREMENT,
        group_id         INTEGER NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
        name             TEXT    NOT NULL,
        rom_path         TEXT    NOT NULL,
        boxart_path      TEXT,
        cart_image_path  TEXT,
        manual_pdf_path  TEXT,
        last_played      TEXT,
        play_count       INTEGER NOT NULL DEFAULT 0,
        created_at       TEXT    NOT NULL DEFAULT (datetime('now'))
    );
    CREATE INDEX idx_games_group ON games(group_id);",
    // 2: boxart shape per group
    "ALTER TABLE groups ADD COLUMN boxart_orientation TEXT NOT NULL DEFAULT 'portrait'
        CHECK (boxart_orientation IN ('portrait', 'landscape'));",
];

/// Open (or create) the database file and bring the schema up to date.
pub fn open(path: &Path) -> AppResult<Connection> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    init(Connection::open(path)?)
}

#[cfg(test)]
pub fn open_in_memory() -> AppResult<Connection> {
    init(Connection::open_in_memory()?)
}

fn init(mut conn: Connection) -> AppResult<Connection> {
    conn.pragma_update(None, "foreign_keys", true)?;
    migrate(&mut conn)?;
    Ok(conn)
}

fn migrate(conn: &mut Connection) -> AppResult<()> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (i + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}
