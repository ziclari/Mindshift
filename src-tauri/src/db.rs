use rusqlite::{Connection, Result};
use std::{fs, path::Path};

const DEFAULT_DB_PATH: &str = "../data/notes.db";

pub fn open_database() -> Result<Connection> {
    if let Some(parent) = Path::new(DEFAULT_DB_PATH).parent() {
        let _ = fs::create_dir_all(parent);
    }
    let conn = Connection::open(DEFAULT_DB_PATH)?;
    init(&conn)?;
    Ok(conn)
}

pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(include_str!("schema.sql"))?;
    Ok(())
}
