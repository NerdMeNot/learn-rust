//! The ten-minute version: `todo add <text>`, `todo done <id>`, `todo list`.
use std::env;
use std::fs;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Task {
    id: u32,
    text: String,
    done: bool,
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let text = fs::read_to_string("todo.json").unwrap();
    let mut tasks: Vec<Task> = serde_json::from_str(&text).unwrap();
    match args[0].as_str() {
        "add" => {
            let id = tasks.len() as u32 + 1;
            tasks.push(Task {
                id,
                text: args[1].clone(),
                done: false,
            });
        }
        "done" => {
            let id: u32 = args[1].parse().unwrap();
            tasks.iter_mut().find(|t| t.id == id).unwrap().done = true;
        }
        _ => {}
    }
    for t in &tasks {
        println!("[{}] {} {}", if t.done { 'x' } else { ' ' }, t.id, t.text);
    }
    fs::write("todo.json", serde_json::to_string_pretty(&tasks).unwrap()).unwrap();
}
