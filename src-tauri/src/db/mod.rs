use once_cell::sync::OnceCell;
use rusqlite::{params, Connection, Result};
use std::path::PathBuf;
use std::sync::Mutex;

use crate::models::EventDraft;

static DB: OnceCell<Mutex<Connection>> = OnceCell::new();

fn db_path() -> PathBuf {
    let mut path = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    path.push("sarthe_race_engineer.sqlite");
    path
}

pub fn init() -> Result<()> {
    if DB.get().is_some() {
        return Ok(());
    }
    let conn = Connection::open(db_path())?;
    conn.execute_batch(include_str!("../../migrations/schema.sql"))?;
    let _ = DB.set(Mutex::new(conn));
    Ok(())
}

pub fn with_conn<T>(f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
    init()?;
    let conn = DB.get().expect("database initialized").lock().expect("db lock");
    f(&conn)
}

pub fn create_event(event: &EventDraft) -> Result<i64> {
    with_conn(|conn| {
        conn.execute(
            "INSERT INTO events (name, track, car, duration_hours, driver_count, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![event.name, event.track, event.car, event.duration_hours, event.driver_count, event.notes],
        )?;
        Ok(conn.last_insert_rowid())
    })
}
