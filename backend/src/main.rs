mod baskets;
mod db;
mod notes;

fn main() -> rusqlite::Result<()> {
    let conn = db::open_database()?;
    println!("Baskets: {}", baskets::list(&conn)?.len());
    Ok(())
}
