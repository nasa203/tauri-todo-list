// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use rusqlite::{Connection};
//use chrono::{NaiveDate};

#[derive(serde::Serialize)]
struct Task {
    id: i64,
    taskname: String,
    taskdesc: String,
    parent: i64,
    priority: i64,
    duedate: String,
    completed: bool,
}
/*/
fn unix_timestamp(time: &str) -> Option<i64> {
    if time.is_empty() {
        return None;
    }
    let ndt = NaiveDate::parse_from_str(time, "%Y-%m-%d").ok()?;
    Some(ndt.and_hms_opt(0, 0, 0).unwrap().and_utc().timestamp())
}
*/


#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn add_task(taskname: &str, taskdesc: &str, parent: Option<i32>, priority: Option<i32>, duedate: Option<&str>, completed: bool) -> String{
    let parent = parent.unwrap_or(0);
    let priority = priority.unwrap_or(-1);
    let duedate = duedate.unwrap_or("");
    let conn = Connection::open("data.db").expect("Failed to open database in add_task");
    conn.execute(
        "INSERT INTO todo (taskname, taskdesc, parent, priority, duedate, completed) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![taskname, taskdesc, parent, priority, duedate, completed],
    ).expect("Failed to insert task in add_task");
    conn.close().expect("Failed to close database connection in add_task");
    "Success".to_string()
}

#[tauri::command]
fn del_tree(id: i32) -> String{
    let conn = Connection::open("data.db").expect("Failed to open database in del_tree");
    conn.execute(
        "WITH RECURSIVE subtree(id) AS (
            SELECT id
            FROM todo
            WHERE id = ?1
            UNION
            SELECT todo.id
            FROM todo
            JOIN subtree ON todo.parent = subtree.id
        )
        DELETE FROM todo
        WHERE id IN (SELECT id FROM subtree);", 
        rusqlite::params![id],
    ).expect("Failed to delete subtree in del_tree");

    conn.close().expect("Failed to close database connection in del_tree");
    "Success".to_string()
}

#[tauri::command]
fn del_clean(id: i32) -> String{
    let conn = Connection::open("data.db").expect("Failed to open database in del_clean");
    let parent: Option<i32> = conn.query_row(
        "SELECT parent FROM todo WHERE id = ?1",
        [id],
        |row| row.get(0),
    ).expect("Failed to query parent in del_clean");
    conn.execute(
        "UPDATE todo
        SET parent = ?1
        WHERE parent = ?2;", 
    rusqlite::params![parent, id]).expect("Failed to move up tasks in del_clean");
    conn.execute(
        "DELETE FROM todo WHERE id = ?", rusqlite::params![id],
    ).expect("Failed to delete task in del_clean");
    "Success".to_string()
}



#[tauri::command]
fn move_up(from: i32) -> String {
    let conn = Connection::open("data.db").expect("Failed to open database in move_up");
    let parent: Option<i32> = conn.query_row(
        "SELECT parent FROM todo WHERE id = ?1",
        [from],
        |row| row.get(0),
    ).expect("Failed to query parent in move_up");
    if parent == None{
        return "somethings wrong parent is none in move_up".to_string();
    } 
    if parent == Some(0) {
        return "Already a main project".to_string();
    }
    let parents_parent: Option<i32> = conn.query_row(
        "SELECT parent FROM todo WHERE id=?",
        [parent.unwrap()],
        |row| row.get(0)
    ).expect("Failed to query parent's parent in move_up");
    if parents_parent == None{
        return "somethings wrong parents_parent is none in move_up".to_string();
    }
    conn.execute(
        "UPDATE todo SET parent = ? WHERE id = ?",
        rusqlite::params![parents_parent, from],
    ).expect("Failed to update table in move_up");
    conn.close().expect("Failed to close connection in move_up");
    "Success".to_string()
}
#[tauri::command]
fn move_down(from: i32, to: i32) -> String{
    let conn = Connection::open("data.db").expect("Failed to open database in move_down");
    let exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM todo WHERE id = ?1",
        [to],
        |row| row.get(0),
    ).expect("Failed to check target in move_down");

    if exists == 0 {
        return "Target task doesn't exist".to_string();
    }

    let in_subtree: i64 = conn.query_row(
        "WITH RECURSIVE sub(id) AS (
            SELECT id FROM todo WHERE id = ?1
            UNION ALL
            SELECT t.id FROM todo t JOIN sub s ON t.parent = s.id
        )
        SELECT COUNT(*) FROM sub WHERE id = ?2",
        rusqlite::params![from, to],
        |row| row.get(0),
    ).expect("Failed subtree check in move_down");
    if in_subtree > 0 {
        return "Can't move a task into itself or its own subtask".to_string();
    }
    conn.execute(
        "UPDATE todo SET parent = ? WHERE id = ?",
        rusqlite::params![to, from],
    ).expect("Failed to update table in move_down");
    conn.close().expect("Failed to close connection in move_down");
    "Success".to_string()
}

#[tauri::command]
fn query_children(id: i32) -> Vec<Task>{
    let conn = Connection::open("data.db").expect("Failed to open database in query_children");
    let mut children = Vec::new();
    let mut stmt = conn.prepare("SELECT id, taskname, taskdesc, parent, priority, duedate, completed FROM todo WHERE parent = ?1").expect("Failed to complete stmt in query_children");
    let rows = stmt.query_map([id], 
    |row|{
        Ok(Task {
            id: row.get(0)?,
            taskname: row.get(1)?,
            taskdesc: row.get(2)?,
            parent: row.get(3)?,
            priority: row.get(4)?,
            duedate: row.get(5)?,
            completed: row.get(6)?,
        })
    } ).expect("Failed to query children in query_children");
    for task in rows {
        children.push(task.expect("Failed to read row in query_children"));
    }
    children
}

#[tauri::command]
fn query_all() -> Vec<Task>{
    let conn = Connection::open("data.db").expect("Failed to open database in query_all");
    let mut tasks = Vec::new();
    let mut stmt = conn.prepare("SELECT id, taskname, taskdesc, parent, priority, duedate, completed FROM todo").expect("Failed to complete stmt in query_children");
    let rows = stmt.query_map([], 
    |row|{
        Ok(Task {
            id: row.get(0)?,
            taskname: row.get(1)?,
            taskdesc: row.get(2)?,
            parent: row.get(3)?,
            priority: row.get(4)?,
            duedate: row.get(5)?,
            completed: row.get(6)?,
        })
    } ).expect("Failed to query rows in query_all");
    for task in rows {
        tasks.push(task.expect("Failed to read row in query_all"));
    }
    tasks
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, add_task, del_tree, del_clean, move_up, move_down, query_children, query_all])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

