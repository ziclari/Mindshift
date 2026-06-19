use chrono::Utc;
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub basket_id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub position: i64,
    pub is_archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteInput {
    pub title: String,
    pub content: String,
    pub basket_id: Option<String>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub position: i64,
    pub is_archived: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteMove {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub basket_id: Option<String>,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteUpdate {
    pub id: String,
    pub title: String,
    pub content: String,
    pub basket_id: Option<String>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub position: i64,
    pub is_archived: bool,
}

pub fn create(
    conn: &Connection,
    title: &str,
    content: &str,
    basket_id: Option<&str>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    position: i64,
    is_archived: bool,
) -> Result<Note> {
    let now = Utc::now().to_rfc3339();
    let note = Note {
        id: Uuid::new_v4().to_string(),
        title: title.to_string(),
        content: content.to_string(),
        basket_id: basket_id.unwrap_or_default().to_string(),
        x,
        y,
        width,
        height,
        position,
        is_archived,
        created_at: now.clone(),
        updated_at: now,
    };

    conn.execute(
        "INSERT INTO notes (id, title, content, basket_id, x, y, width, height, position, is_archived, created_at, updated_at)
         VALUES (?1, ?2, ?3, NULLIF(?4, ''), ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            note.id,
            note.title,
            note.content,
            note.basket_id,
            note.x,
            note.y,
            note.width,
            note.height,
            note.position,
            note.is_archived,
            note.created_at,
            note.updated_at
        ],
    )?;

    Ok(note)
}

pub fn list(conn: &Connection, basket_id: &str) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, content, basket_id, x, y, width, height, position, is_archived, created_at, updated_at
         FROM notes
         WHERE basket_id = ?1
         ORDER BY position ASC, created_at DESC",
    )?;

    let notes = stmt
        .query_map(params![basket_id], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
                basket_id: row.get(3)?,
                x: row.get(4)?,
                y: row.get(5)?,
                width: row.get(6)?,
                height: row.get(7)?,
                position: row.get(8)?,
                is_archived: row.get::<_, i64>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(notes)
}

pub fn list_in_basket(conn: &Connection, basket_id: Option<&str>) -> Result<Vec<Note>> {
    if let Some(basket_id) = basket_id {
        return list(conn, basket_id);
    }

    let mut stmt = conn.prepare(
        "SELECT id, title, content, basket_id, x, y, width, height, position, is_archived, created_at, updated_at
         FROM notes
         WHERE basket_id IS NULL
         ORDER BY position ASC, created_at ASC",
    )?;

    let notes = stmt
        .query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
                basket_id: row.get(3)?,
                x: row.get(4)?,
                y: row.get(5)?,
                width: row.get(6)?,
                height: row.get(7)?,
                position: row.get(8)?,
                is_archived: row.get::<_, i64>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(notes)
}

pub fn list_all(conn: &Connection) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, content, basket_id, x, y, width, height, position, is_archived, created_at, updated_at
         FROM notes
         ORDER BY position ASC, created_at ASC",
    )?;

    let notes = stmt
        .query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
                basket_id: row.get(3)?,
                x: row.get(4)?,
                y: row.get(5)?,
                width: row.get(6)?,
                height: row.get(7)?,
                position: row.get(8)?,
                is_archived: row.get::<_, i64>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(notes)
}

pub fn get(conn: &Connection, id: &str) -> Result<Option<Note>> {
    conn.query_row(
        "SELECT id, title, content, basket_id, x, y, width, height, position, is_archived, created_at, updated_at
         FROM notes WHERE id = ?1",
        params![id],
        |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
                basket_id: row.get(3)?,
                x: row.get(4)?,
                y: row.get(5)?,
                width: row.get(6)?,
                height: row.get(7)?,
                position: row.get(8)?,
                is_archived: row.get::<_, i64>(9)? != 0,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        },
    )
    .map(Some)
    .or_else(|err| {
        if matches!(err, rusqlite::Error::QueryReturnedNoRows) {
            Ok(None)
        } else {
            Err(err)
        }
    })
}

pub fn update(
    conn: &Connection,
    id: &str,
    title: &str,
    content: &str,
    basket_id: Option<&str>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    position: i64,
    is_archived: bool,
) -> Result<bool> {
    let updated_at = Utc::now().to_rfc3339();
    let changed = conn.execute(
        "UPDATE notes
         SET title = ?1, content = ?2, basket_id = NULLIF(?3, ''), x = ?4, y = ?5, width = ?6, height = ?7, position = ?8, is_archived = ?9, updated_at = ?10
         WHERE id = ?11",
        params![
            title,
            content,
            basket_id,
            x,
            y,
            width,
            height,
            position,
            is_archived,
            updated_at,
            id
        ],
    )?;
    Ok(changed > 0)
}

pub fn delete(conn: &Connection, id: &str) -> Result<bool> {
    let changed = conn.execute("DELETE FROM notes WHERE id = ?1", params![id])?;
    Ok(changed > 0)
}

pub fn move_note(conn: &Connection, id: &str, x: f64, y: f64, basket_id: Option<&str>, position: i64) -> Result<bool> {
    let updated_at = Utc::now().to_rfc3339();
    let changed = conn.execute(
        "UPDATE notes
         SET x = ?1, y = ?2, basket_id = NULLIF(?3, ''), position = ?4, updated_at = ?5
         WHERE id = ?6",
        params![x, y, basket_id, position, updated_at, id],
    )?;
    Ok(changed > 0)
}

pub fn create_from_input(conn: &Connection, input: NoteInput) -> Result<Note> {
    create(
        conn,
        &input.title,
        &input.content,
        input.basket_id.as_deref(),
        input.x,
        input.y,
        input.width,
        input.height,
        input.position,
        input.is_archived,
    )
}

pub fn update_from_input(conn: &Connection, input: NoteUpdate) -> Result<bool> {
    update(
        conn,
        &input.id,
        &input.title,
        &input.content,
        input.basket_id.as_deref(),
        input.x,
        input.y,
        input.width,
        input.height,
        input.position,
        input.is_archived,
    )
}

pub fn move_from_input(conn: &Connection, input: NoteMove) -> Result<bool> {
    move_note(conn, &input.id, input.x, input.y, input.basket_id.as_deref(), input.position)
}

#[tauri::command]
pub fn create_note(input: NoteInput) -> Result<Note, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    create_from_input(&conn, input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_notes(basket_id: String) -> Result<Vec<Note>, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    list(&conn, &basket_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_notes_in_basket(basket_id: Option<String>) -> Result<Vec<Note>, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    list_in_basket(&conn, basket_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_all_notes() -> Result<Vec<Note>, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    list_all(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_note(id: String) -> Result<Option<Note>, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    get(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_note(input: NoteUpdate) -> Result<bool, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    update_from_input(&conn, input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_note(id: String) -> Result<bool, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    delete(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn move_note_command(input: NoteMove) -> Result<bool, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    move_from_input(&conn, input).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{baskets, db};

    #[test]
    fn note_crud_round_trip() {
        let conn = Connection::open_in_memory().unwrap();
        db::init(&conn).unwrap();
        let basket = baskets::create(&conn, "Inbox", None, None, None, None, 0, 32.0, 32.0, 280.0, 120.0).unwrap();

        let note = create(
            &conn,
            "Hello",
            "World",
            Some(&basket.id),
            0.0,
            0.0,
            280.0,
            180.0,
            0,
            false,
        )
        .unwrap();
        assert_eq!(list(&conn, &basket.id).unwrap().len(), 1);
        assert_eq!(get(&conn, &note.id).unwrap().unwrap().title, "Hello");
        assert!(update(
            &conn,
            &note.id,
            "Updated",
            "Body",
            Some(&basket.id),
            1.0,
            2.0,
            300.0,
            200.0,
            1,
            true
        )
        .unwrap());
        assert_eq!(get(&conn, &note.id).unwrap().unwrap().title, "Updated");
        assert!(delete(&conn, &note.id).unwrap());
        assert!(get(&conn, &note.id).unwrap().is_none());
    }
}
