use chrono::Utc;
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Basket {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub parent_id: Option<String>,
    pub position: i64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BasketInput {
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub parent_id: Option<String>,
    pub position: i64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BasketUpdate {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub parent_id: Option<String>,
    pub position: i64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

pub fn create(
    conn: &Connection,
    name: &str,
    description: Option<&str>,
    color: Option<&str>,
    icon: Option<&str>,
    parent_id: Option<&str>,
    position: i64,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<Basket> {
    let now = Utc::now().to_rfc3339();
    let basket = Basket {
        id: Uuid::new_v4().to_string(),
        name: name.to_string(),
        description: description.map(str::to_string),
        color: color.map(str::to_string),
        icon: icon.map(str::to_string),
        parent_id: parent_id.map(str::to_string),
        position,
        x,
        y,
        width,
        height,
        created_at: now.clone(),
        updated_at: now,
    };

    conn.execute(
        "INSERT INTO baskets (id, name, description, color, icon, parent_id, position, x, y, width, height, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            basket.id,
            basket.name,
            basket.description,
            basket.color,
            basket.icon,
            basket.parent_id,
            basket.position,
            basket.x,
            basket.y,
            basket.width,
            basket.height,
            basket.created_at,
            basket.updated_at
        ],
    )?;

    Ok(basket)
}

pub fn list(conn: &Connection) -> Result<Vec<Basket>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, description, color, icon, parent_id, position, x, y, width, height, created_at, updated_at
         FROM baskets
         ORDER BY created_at DESC",
    )?;

    let baskets = stmt
        .query_map([], |row| {
            Ok(Basket {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                color: row.get(3)?,
                icon: row.get(4)?,
                parent_id: row.get(5)?,
                position: row.get(6)?,
                x: row.get(7)?,
                y: row.get(8)?,
                width: row.get(9)?,
                height: row.get(10)?,
                created_at: row.get(11)?,
                updated_at: row.get(12)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(baskets)
}

pub fn list_in_parent(conn: &Connection, parent_id: Option<&str>) -> Result<Vec<Basket>> {
    if let Some(parent_id) = parent_id {
        let mut stmt = conn.prepare(
            "SELECT id, name, description, color, icon, parent_id, position, x, y, width, height, created_at, updated_at
             FROM baskets
             WHERE parent_id = ?1
             ORDER BY position ASC, created_at DESC",
        )?;
        let baskets = stmt
            .query_map(params![parent_id], |row| {
                Ok(Basket {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    color: row.get(3)?,
                    icon: row.get(4)?,
                    parent_id: row.get(5)?,
                    position: row.get(6)?,
                    x: row.get(7)?,
                    y: row.get(8)?,
                    width: row.get(9)?,
                    height: row.get(10)?,
                    created_at: row.get(11)?,
                    updated_at: row.get(12)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        return Ok(baskets);
    }

    let mut stmt = conn.prepare(
        "SELECT id, name, description, color, icon, parent_id, position, x, y, width, height, created_at, updated_at
         FROM baskets
         WHERE parent_id IS NULL
         ORDER BY position ASC, created_at DESC",
    )?;

    let baskets = stmt
        .query_map([], |row| {
            Ok(Basket {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                color: row.get(3)?,
                icon: row.get(4)?,
                parent_id: row.get(5)?,
                position: row.get(6)?,
                x: row.get(7)?,
                y: row.get(8)?,
                width: row.get(9)?,
                height: row.get(10)?,
                created_at: row.get(11)?,
                updated_at: row.get(12)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(baskets)
}

pub fn get(conn: &Connection, id: &str) -> Result<Option<Basket>> {
    conn.query_row(
        "SELECT id, name, description, color, icon, parent_id, position, x, y, width, height, created_at, updated_at
         FROM baskets WHERE id = ?1",
        params![id],
        |row| {
            Ok(Basket {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                color: row.get(3)?,
                icon: row.get(4)?,
                parent_id: row.get(5)?,
                position: row.get(6)?,
                x: row.get(7)?,
                y: row.get(8)?,
                width: row.get(9)?,
                height: row.get(10)?,
                created_at: row.get(11)?,
                updated_at: row.get(12)?,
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

pub fn descendants_include(conn: &Connection, ancestor_id: &str, candidate_parent_id: &str) -> Result<bool> {
    if ancestor_id == candidate_parent_id {
        return Ok(true);
    }

    let mut current = candidate_parent_id.to_string();
    while let Some(parent) = get(conn, &current)? {
        if let Some(next) = parent.parent_id.as_deref() {
            if next == ancestor_id {
                return Ok(true);
            }
            current = next.to_string();
        } else {
            break;
        }
    }

    Ok(false)
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: &str,
    description: Option<&str>,
    color: Option<&str>,
    icon: Option<&str>,
    parent_id: Option<&str>,
    position: i64,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<bool> {
    let updated_at = Utc::now().to_rfc3339();
    let changed = conn.execute(
        "UPDATE baskets
         SET name = ?1, description = ?2, color = ?3, icon = ?4, parent_id = ?5, position = ?6, x = ?7, y = ?8, width = ?9, height = ?10, updated_at = ?11
         WHERE id = ?12",
        params![
            name,
            description,
            color,
            icon,
            parent_id,
            position,
            x,
            y,
            width,
            height,
            updated_at,
            id
        ],
    )?;
    Ok(changed > 0)
}

pub fn delete(conn: &Connection, id: &str) -> Result<bool> {
    let changed = conn.execute("DELETE FROM baskets WHERE id = ?1", params![id])?;
    Ok(changed > 0)
}

pub fn create_from_input(conn: &Connection, input: BasketInput) -> Result<Basket> {
    create(
        conn,
        &input.name,
        input.description.as_deref(),
        input.color.as_deref(),
        input.icon.as_deref(),
        input.parent_id.as_deref(),
        input.position,
        input.x,
        input.y,
        input.width,
        input.height,
    )
}

pub fn update_from_input(conn: &Connection, input: BasketUpdate) -> Result<bool> {
    if let Some(parent_id) = input.parent_id.as_deref() {
        if descendants_include(conn, &input.id, parent_id)? {
            return Ok(false);
        }
    }
    update(
        conn,
        &input.id,
        &input.name,
        input.description.as_deref(),
        input.color.as_deref(),
        input.icon.as_deref(),
        input.parent_id.as_deref(),
        input.position,
        input.x,
        input.y,
        input.width,
        input.height,
    )
}

#[tauri::command]
pub fn create_basket(input: BasketInput) -> Result<Basket, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    create_from_input(&conn, input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_baskets() -> Result<Vec<Basket>, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    list(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_baskets_in_parent(parent_id: Option<String>) -> Result<Vec<Basket>, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    list_in_parent(&conn, parent_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_basket(id: String) -> Result<Option<Basket>, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    get(&conn, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_basket(input: BasketUpdate) -> Result<bool, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    update_from_input(&conn, input).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_basket(id: String) -> Result<bool, String> {
    let conn = crate::db::open_database().map_err(|e| e.to_string())?;
    delete(&conn, &id).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn basket_crud_round_trip() {
        let conn = Connection::open_in_memory().unwrap();
        db::init(&conn).unwrap();

        let basket = create(&conn, "Work", None, None, None, None, 0, 32.0, 32.0, 280.0, 120.0).unwrap();
        assert_eq!(list(&conn).unwrap().len(), 1);
        assert_eq!(get(&conn, &basket.id).unwrap().unwrap().name, "Work");
        assert!(update(&conn, &basket.id, "Home", None, None, None, None, 1, 64.0, 64.0, 300.0, 140.0).unwrap());
        assert_eq!(get(&conn, &basket.id).unwrap().unwrap().name, "Home");
        assert!(delete(&conn, &basket.id).unwrap());
        assert!(get(&conn, &basket.id).unwrap().is_none());
    }
}
