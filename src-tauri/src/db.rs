use rusqlite::{Connection, Result};
use std::path::Path;

const DEFAULT_DB_PATH: &str = "../data/notes.db";

pub fn open_database() -> Result<Connection> {
    let conn = Connection::open(DEFAULT_DB_PATH)?;
    init(&conn)?;
    Ok(conn)
}

pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(include_str!("schema.sql"))?;
    Ok(())
}

pub fn database_exists() -> bool {
    Path::new(DEFAULT_DB_PATH).exists()
}
