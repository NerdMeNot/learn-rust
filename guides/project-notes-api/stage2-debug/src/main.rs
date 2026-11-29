//! Version 2: every change is also written to notes.json.
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize)]
struct Note {
    id: i64,
    text: String,
}

#[derive(Deserialize)]
struct NewNote {
    text: String,
}

type Notes = Arc<Mutex<Vec<Note>>>;

#[tokio::main]
async fn main() {
    let notes: Notes = Arc::default();
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/notes", get(list).post(create))
        .with_state(notes);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

async fn list(State(notes): State<Notes>) -> Json<Vec<Note>> {
    Json(notes.lock().unwrap().clone())
}

#[axum::debug_handler]
async fn create(State(notes): State<Notes>, Json(new): Json<NewNote>) -> (StatusCode, Json<Note>) {
    let mut notes = notes.lock().unwrap();
    let note = Note {
        id: notes.len() as i64 + 1,
        text: new.text,
    };
    notes.push(note.clone());
    // Save while still holding the lock, so two requests can't write the file at once.
    let json = serde_json::to_vec(&*notes).unwrap();
    tokio::fs::write("notes.json", json).await.unwrap();
    (StatusCode::CREATED, Json(note))
}
