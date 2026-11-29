use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand};
use todo::{List, load, lock, save};

/// A to-do list kept in a JSON file
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Where the list is stored
    #[arg(long, global = true, default_value = "todo.json")]
    file: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add a task
    Add {
        /// What to do
        text: String,
        /// 1 (high) to 3 (low)
        #[arg(short, long, default_value_t = 2)]
        priority: u8,
    },
    /// Show the tasks
    List {
        /// Hide finished tasks
        #[arg(long)]
        open: bool,
    },
    /// Mark a task as done
    Done { id: u32 },
    /// Delete a task
    Remove { id: u32 },
    /// Delete every finished task
    Clear,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        // Whoever read our output stopped reading (`todo list | head -1`). Not a failure.
        Err(e) if is_broken_pipe(&e) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e:?}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let mut out = io::stdout().lock();
    // Held until `run` returns: one `todo` at a time reads, changes and saves the list.
    let _lock = lock(&cli.file)?;
    let mut list: List = load(&cli.file)?;
    match cli.command {
        Command::Add { text, priority } => {
            writeln!(out, "added {}", list.add(&text, priority)?)?;
            save(&list, &cli.file)?;
        }
        Command::List { open } => {
            let shown: Vec<_> = list.tasks().iter().filter(|t| !open || !t.done).collect();
            if shown.is_empty() {
                writeln!(out, "no tasks")?;
            }
            for task in shown {
                writeln!(out, "{task}")?;
            }
        }
        Command::Done { id } => {
            writeln!(out, "finished {}", list.complete(id)?)?;
            save(&list, &cli.file)?;
        }
        Command::Remove { id } => {
            writeln!(out, "removed {}", list.remove(id)?)?;
            save(&list, &cli.file)?;
        }
        Command::Clear => {
            writeln!(out, "cleared {} finished tasks", list.clear_done())?;
            save(&list, &cli.file)?;
        }
    }
    Ok(())
}

fn is_broken_pipe(e: &anyhow::Error) -> bool {
    e.downcast_ref::<io::Error>()
        .is_some_and(|e| e.kind() == ErrorKind::BrokenPipe)
}
