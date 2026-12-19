use crate::db::Db;
use crate::error::{AppError, AppResult};
use crate::models::Group;
use rusqlite::{params, Connection, OptionalExtension, Row};
use tauri::State;

const COLUMNS: &str = "id, name, command_template, image_path, sort_order, created_at";

fn from_row(r: &Row) -> rusqlite::Result<Group> {
    Ok(Group {
        id: r.get(0)?,
        name: r.get(1)?,
        command_template: r.get(2)?,
        image_path: r.get(3)?,
        sort_order: r.get(4)?,
        created_at: r.get(5)?,
    })
}

/// Trim and validate the user's input. The template must contain `{rom}`.
fn validate(name: &str, command_template: &str) -> AppResult<(String, String)> {
    let name = name.trim();
    let template = command_template.trim();
    if name.is_empty() {
        return Err(AppError::Invalid("The group needs a name.".into()));
    }
    if !template.contains("{rom}") {
        return Err(AppError::Invalid(
            "The command must contain {rom} where the ROM path goes.".into(),
        ));
    }
    if shlex::split(template).is_none() {
        return Err(AppError::Invalid(
            "The command has an unclosed quote or a trailing backslash.".into(),
        ));
    }
    Ok((name.to_string(), template.to_string()))
}

pub fn get(conn: &Connection, id: i64) -> AppResult<Group> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM groups WHERE id = ?1"),
        [id],
        from_row,
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound(format!("Group {id} not found.")))
}

pub fn list(conn: &Connection) -> AppResult<Vec<Group>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM groups ORDER BY sort_order, id"
    ))?;
    let rows = stmt.query_map([], from_row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn create(conn: &Connection, name: &str, command_template: &str) -> AppResult<Group> {
    let (name, template) = validate(name, command_template)?;
    conn.execute(
        "INSERT INTO groups (name, command_template, sort_order)
         VALUES (?1, ?2, (SELECT COALESCE(MAX(sort_order), -1) + 1 FROM groups))",
        params![name, template],
    )?;
    get(conn, conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, name: &str, command_template: &str) -> AppResult<Group> {
    let (name, template) = validate(name, command_template)?;
    let changed = conn.execute(
        "UPDATE groups SET name = ?1, command_template = ?2 WHERE id = ?3",
        params![name, template, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Group {id} not found.")));
    }
    get(conn, id)
}

/// Deletes the group and, through ON DELETE CASCADE, all of its games.
pub fn delete(conn: &Connection, id: i64) -> AppResult<()> {
    conn.execute("DELETE FROM groups WHERE id = ?1", [id])?;
    Ok(())
}

/// Set `sort_order` to each id's position in `ids`.
pub fn reorder(conn: &mut Connection, ids: &[i64]) -> AppResult<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare("UPDATE groups SET sort_order = ?1 WHERE id = ?2")?;
        for (pos, id) in ids.iter().enumerate() {
            stmt.execute(params![pos as i64, id])?;
        }
    }
    tx.commit()?;
    Ok(())
}

// ---- Tauri commands ----

#[tauri::command]
pub fn list_groups(db: State<Db>) -> AppResult<Vec<Group>> {
    list(&db.conn())
}

#[tauri::command]
pub fn create_group(db: State<Db>, name: String, command_template: String) -> AppResult<Group> {
    create(&db.conn(), &name, &command_template)
}

#[tauri::command]
pub fn update_group(
    db: State<Db>,
    id: i64,
    name: String,
    command_template: String,
) -> AppResult<Group> {
    update(&db.conn(), id, &name, &command_template)
}

#[tauri::command]
pub fn delete_group(db: State<Db>, id: i64) -> AppResult<()> {
    delete(&db.conn(), id)
}

#[tauri::command]
pub fn reorder_groups(db: State<Db>, ids: Vec<i64>) -> AppResult<()> {
    reorder(&mut db.conn(), &ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn create_list_update_delete() {
        let conn = open_in_memory().unwrap();
        let a = create(&conn, " SNES ", "mednafen {rom}").unwrap();
        let b = create(&conn, "PS1", "duckstation-qt {rom}").unwrap();
        assert_eq!(a.name, "SNES");
        assert_eq!((a.sort_order, b.sort_order), (0, 1));

        let a = update(&conn, a.id, "Super Nintendo", "snes9x {rom}").unwrap();
        assert_eq!(a.command_template, "snes9x {rom}");

        delete(&conn, b.id).unwrap();
        assert_eq!(list(&conn).unwrap(), vec![a]);
    }

    #[test]
    fn rejects_bad_input() {
        let conn = open_in_memory().unwrap();
        assert!(create(&conn, "", "x {rom}").is_err());
        assert!(create(&conn, "SNES", "mednafen").is_err());
        assert!(create(&conn, "SNES", "mednafen '{rom}").is_err());
        assert!(update(&conn, 99, "SNES", "x {rom}").is_err());
    }

    #[test]
    fn reorder_changes_list_order() {
        let mut conn = open_in_memory().unwrap();
        let a = create(&conn, "A", "x {rom}").unwrap();
        let b = create(&conn, "B", "x {rom}").unwrap();
        let c = create(&conn, "C", "x {rom}").unwrap();
        reorder(&mut conn, &[c.id, a.id, b.id]).unwrap();
        let names: Vec<_> = list(&conn).unwrap().into_iter().map(|g| g.name).collect();
        assert_eq!(names, ["C", "A", "B"]);
    }
}
