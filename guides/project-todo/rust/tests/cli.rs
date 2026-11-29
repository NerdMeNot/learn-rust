//! Tests that run the real `todo` binary, the way a user does.
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// A private folder for one test's list file, removed when the test ends.
struct Sandbox {
    dir: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("todo-cli-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Sandbox { dir }
    }

    fn file(&self) -> PathBuf {
        self.dir.join("todo.json")
    }

    /// Run `todo --file <this sandbox's file> <args...>`.
    fn todo(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_todo"))
            .arg("--file")
            .arg(self.file())
            .args(args)
            .output()
            .expect("the binary starts")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_new_list_is_empty() {
    let sb = Sandbox::new("empty");
    let out = sb.todo(&["list"]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "no tasks\n");
}

#[test]
fn added_tasks_are_listed_and_kept_between_runs() {
    let sb = Sandbox::new("add");
    let out = sb.todo(&["add", "write the page", "-p", "1"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stdout(&out), "added [ ]  1  p1  write the page\n");
    assert_eq!(stdout(&sb.todo(&["list"])), "[ ]  1  p1  write the page\n");
}

#[test]
fn done_tasks_can_be_hidden() {
    let sb = Sandbox::new("done");
    sb.todo(&["add", "one"]);
    sb.todo(&["add", "two"]);
    sb.todo(&["done", "1"]);
    assert_eq!(stdout(&sb.todo(&["list", "--open"])), "[ ]  2  p2  two\n");
}

#[test]
fn an_unknown_id_fails_with_a_message() {
    let sb = Sandbox::new("unknown-id");
    let out = sb.todo(&["done", "9"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stderr(&out).contains("no task with id 9"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn a_bad_priority_is_refused_and_nothing_is_saved() {
    let sb = Sandbox::new("bad-priority");
    let out = sb.todo(&["add", "x", "-p", "5"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("priority must be 1, 2 or 3, not 5"));
    assert!(!sb.file().exists());
}

#[test]
fn a_corrupt_file_is_reported_with_its_path() {
    let sb = Sandbox::new("corrupt");
    fs::write(sb.file(), "{oops").unwrap();
    let out = sb.todo(&["list"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.contains("todo.json is not a valid to-do file"), "{err}");
    assert!(err.contains("Caused by"), "{err}");
}

#[test]
fn a_usage_error_exits_with_2() {
    let sb = Sandbox::new("usage");
    let out = sb.todo(&["add"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("Usage:"));
}

#[test]
fn clear_deletes_only_finished_tasks() {
    let sb = Sandbox::new("clear");
    for text in ["one", "two", "three"] {
        sb.todo(&["add", text]);
    }
    sb.todo(&["done", "1"]);
    sb.todo(&["done", "2"]);
    assert_eq!(stdout(&sb.todo(&["clear"])), "cleared 2 finished tasks\n");
    assert_eq!(stdout(&sb.todo(&["list"])), "[ ]  3  p2  three\n");
}

#[test]
fn fifty_adds_at_once_keep_every_task() {
    let sb = Sandbox::new("at-once");
    let children: Vec<_> = (1..=50)
        .map(|i| {
            Command::new(env!("CARGO_BIN_EXE_todo"))
                .arg("--file")
                .arg(sb.file())
                .args(["add", &format!("task {i}")])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("the binary starts")
        })
        .collect();
    for mut child in children {
        assert!(child.wait().unwrap().success());
    }
    let listed = stdout(&sb.todo(&["list"]));
    let mut ids: Vec<&str> = listed.lines().map(|l| &l[4..6]).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(listed.lines().count(), 50);
    assert_eq!(ids.len(), 50, "every task has its own id");
}

#[test]
fn a_reader_that_stops_early_is_not_an_error() {
    let sb = Sandbox::new("pipe");
    let tasks: Vec<String> = (1..=20000)
        .map(|i| format!(r#"{{"id":{i},"text":"task {i}","priority":2,"done":false}}"#))
        .collect();
    let json = format!(r#"{{"next_id":20000,"tasks":[{}]}}"#, tasks.join(","));
    fs::write(sb.file(), json).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_todo"))
        .arg("--file")
        .arg(sb.file())
        .arg("list")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    let mut first = [0u8; 10];
    child.stdout.take().unwrap().read_exact(&mut first).unwrap();
    // The read end is closed here, with most of the list still to come.
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
}
