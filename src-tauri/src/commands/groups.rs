use crate::db::Db;
use crate::error::{AppError, AppResult};
use crate::models::{Group, Orientation};
use crate::media::{Kind, MediaInput, MediaTxn};
use crate::paths::media_dir;
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::path::Path;
use tauri::State;

const COLUMNS: &str =
    "id, name, command_template, image_path, boxart_orientation, sort_order, created_at";

fn from_row(r: &Row) -> rusqlite::Result<Group> {
    Ok(Group {
        id: r.get(0)?,
        name: r.get(1)?,
        command_template: r.get(2)?,
        image_path: r.get(3)?,
        boxart_orientation: r.get(4)?,
        sort_order: r.get(5)?,
        created_at: r.get(6)?,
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

pub fn create(
    conn: &Connection,
    root: &Path,
    name: &str,
    command_template: &str,
    orientation: Orientation,
    image: &MediaInput,
) -> AppResult<Group> {
    let (name, template) = validate(name, command_template)?;
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "INSERT INTO groups (name, command_template, boxart_orientation, sort_order)
         VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(sort_order), -1) + 1 FROM groups))",
        params![name, template, orientation],
    )?;
    let id = tx.last_insert_rowid();
    let mut media = MediaTxn::new(root);
    let image_path = media.apply(Kind::GroupImage, id, None, image)?;
    tx.execute("UPDATE groups SET image_path = ?1 WHERE id = ?2", params![image_path, id])?;
    tx.commit()?;
    media.commit();
    get(conn, id)
}

pub fn update(
    conn: &Connection,
    root: &Path,
    id: i64,
    name: &str,
    command_template: &str,
    orientation: Orientation,
    image: &MediaInput,
) -> AppResult<Group> {
    let (name, template) = validate(name, command_template)?;
    let current = get(conn, id)?;
    let mut media = MediaTxn::new(root);
    let image_path = media.apply(Kind::GroupImage, id, current.image_path, image)?;
    conn.execute(
        "UPDATE groups SET name = ?1, command_template = ?2, boxart_orientation = ?3,
         image_path = ?4 WHERE id = ?5",
        params![name, template, orientation, image_path, id],
    )?;
    media.commit();
    get(conn, id)
}

/// Deletes the group and, through ON DELETE CASCADE, all of its games,
/// along with their copied media.
pub fn delete(conn: &Connection, root: &Path, id: i64) -> AppResult<()> {
    let mut media = MediaTxn::new(root);
    media.discard(get(conn, id)?.image_path);
    for game in crate::commands::games::list(conn, id)? {
        media.discard(game.boxart_path);
        media.discard(game.cart_image_path);
        media.discard(game.manual_pdf_path);
    }
    conn.execute("DELETE FROM groups WHERE id = ?1", [id])?;
    media.commit();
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
pub fn create_group(
    db: State<Db>,
    name: String,
    command_template: String,
    boxart_orientation: Orientation,
    image: MediaInput,
) -> AppResult<Group> {
    create(&db.conn(), &media_dir(), &name, &command_template, boxart_orientation, &image)
}

#[tauri::command]
pub fn update_group(
    db: State<Db>,
    id: i64,
    name: String,
    command_template: String,
    boxart_orientation: Orientation,
    image: MediaInput,
) -> AppResult<Group> {
    update(&db.conn(), &media_dir(), id, &name, &command_template, boxart_orientation, &image)
}

#[tauri::command]
pub fn delete_group(db: State<Db>, id: i64) -> AppResult<()> {
    delete(&db.conn(), &media_dir(), id)
}

#[tauri::command]
pub fn reorder_groups(db: State<Db>, ids: Vec<i64>) -> AppResult<()> {
    reorder(&mut db.conn(), &ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::media::test_util::{file, temp_dir};

    const KEEP: &MediaInput = &MediaInput::Keep;
    const P: Orientation = Orientation::Portrait;

    pub fn add(conn: &Connection, name: &str) -> Group {
        create(conn, Path::new("/nonexistent"), name, "x {rom}", P, KEEP).unwrap()
    }

    #[test]
    fn create_list_update_delete() {
        let conn = open_in_memory().unwrap();
        let root = Path::new("/nonexistent");
        let a = create(&conn, root, " SNES ", "mednafen {rom}", P, KEEP).unwrap();
        let b = add(&conn, "PS1");
        assert_eq!(a.name, "SNES");
        assert_eq!((a.sort_order, b.sort_order), (0, 1));

        let a = update(&conn, root, a.id, "Super Nintendo", "snes9x {rom}", P, KEEP).unwrap();
        assert_eq!(a.command_template, "snes9x {rom}");

        delete(&conn, root, b.id).unwrap();
        assert_eq!(list(&conn).unwrap(), vec![a]);
    }

    #[test]
    fn rejects_bad_input() {
        let conn = open_in_memory().unwrap();
        let root = Path::new("/nonexistent");
        assert!(create(&conn, root, "", "x {rom}", P, KEEP).is_err());
        assert!(create(&conn, root, "SNES", "mednafen", P, KEEP).is_err());
        assert!(create(&conn, root, "SNES", "mednafen '{rom}", P, KEEP).is_err());
        assert!(update(&conn, root, 99, "SNES", "x {rom}", P, KEEP).is_err());
    }

    #[test]
    fn failed_image_import_creates_nothing() {
        let conn = open_in_memory().unwrap();
        let bad = MediaInput::Set { path: "/missing.png".into() };
        assert!(create(&conn, Path::new("/nonexistent"), "SNES", "x {rom}", P, &bad).is_err());
        assert!(list(&conn).unwrap().is_empty());
    }

    #[test]
    fn image_is_copied_and_removed_with_group() {
        let conn = open_in_memory().unwrap();
        let tmp = temp_dir("group-image");
        let root = tmp.join("media");
        let src = file(&tmp, "snes.png");
        let g = create(&conn, &root, "SNES", "x {rom}", P, &MediaInput::Set { path: src }).unwrap();
        let img = g.image_path.clone().unwrap();
        assert!(Path::new(&img).is_file());
        delete(&conn, &root, g.id).unwrap();
        assert!(!Path::new(&img).exists());
    }

    #[test]
    fn orientation_defaults_to_portrait_and_can_change() {
        let conn = open_in_memory().unwrap();
        let root = Path::new("/nonexistent");
        let g = add(&conn, "SNES");
        assert_eq!(g.boxart_orientation, Orientation::Portrait);
        let g = update(&conn, root, g.id, "SNES", "x {rom}", Orientation::Landscape, KEEP).unwrap();
        assert_eq!(get(&conn, g.id).unwrap().boxart_orientation, Orientation::Landscape);
    }

    #[test]
    fn reorder_changes_list_order() {
        let mut conn = open_in_memory().unwrap();
        let a = add(&conn, "A");
        let b = add(&conn, "B");
        let c = add(&conn, "C");
        reorder(&mut conn, &[c.id, a.id, b.id]).unwrap();
        let names: Vec<_> = list(&conn).unwrap().into_iter().map(|g| g.name).collect();
        assert_eq!(names, ["C", "A", "B"]);
    }
}
