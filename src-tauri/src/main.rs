// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rusqlite::{Connection, Result};


fn main() -> Result<()> {
    let conn = Connection::open("data.db").expect("Failed to open database");
    conn.execute(
    "CREATE TABLE IF NOT EXISTS todo (
        id INTEGER PRIMARY KEY,
        taskname TEXT NOT NULL,
        taskdesc TEXT NOT NULL,
        parent INTEGER, 
        priority INTEGER,
        duedate TEXT,
        completed BOOLEAN NOT NULL DEFAULT 0
        )",
        [],
    )?;
    conn.close().expect("Failed to close database connection");
    todo_list_lib::run();
    Ok(())
}
