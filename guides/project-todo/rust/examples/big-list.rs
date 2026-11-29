//! Writes a list of N tasks (default 200,000) to todo.json, for the runs that need a big file.
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let n: u32 = match std::env::args().nth(1) {
        Some(n) => n.parse()?,
        None => 200_000,
    };
    let mut list = todo::List::default();
    for i in 1..=n {
        list.add(&format!("task number {i}"), 2)?;
    }
    todo::save(&list, Path::new("todo.json"))?;
    println!("wrote {n} tasks to todo.json");
    Ok(())
}
