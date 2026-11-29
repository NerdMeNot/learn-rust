//! Version 4: version 3 with a one-second timeout on every request.
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tower_http::timeout::TimeoutLayer;

#[derive(Serialize)]
struct Note {
    id: i64,
    text: String,
}

#[derive(Deserialize)]
struct NewNote {
    text: String,
}

// A rusqlite Connection can move between threads but not be shared by them, so it goes in a Mutex.
type Db = Arc<Mutex<Connection>>;

#[tokio::main]
async fn main() {
    let conn = Connection::open("notes.db").unwrap();
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY AUTOINCREMENT, text TEXT NOT NULL)",
    )
    .unwrap();
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/notes", get(list).post(create))
        .with_state(Arc::new(Mutex::new(conn)))
        // A request that hasn't finished after a second gets 408 Request Timeout.
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(1),
        ));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

async fn list(State(db): State<Db>) -> Result<Json<Vec<Note>>, StatusCode> {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, text FROM notes ORDER BY id")
        .map_err(internal)?;
    let notes = stmt
        .query_map([], note)
        .and_then(|rows| rows.collect())
        .map_err(internal)?;
    Ok(Json(notes))
}

async fn create(
    State(db): State<Db>,
    Json(new): Json<NewNote>,
) -> Result<(StatusCode, Json<Note>), StatusCode> {
    let conn = db.lock().unwrap();
    let note = conn
        .query_row(
            "INSERT INTO notes (text) VALUES (?1) RETURNING id, text",
            [&new.text],
            note,
        )
        .map_err(internal)?;
    Ok((StatusCode::CREATED, Json(note)))
}

fn note(row: &rusqlite::Row) -> rusqlite::Result<Note> {
    Ok(Note {
        id: row.get(0)?,
        text: row.get(1)?,
    })
}

fn internal(e: rusqlite::Error) -> StatusCode {
    eprintln!("database error: {e}");
    StatusCode::INTERNAL_SERVER_ERROR
}
