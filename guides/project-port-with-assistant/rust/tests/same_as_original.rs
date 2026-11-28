//! Runs the original Python program and this port on the same files, and checks that
//! they print the same thing on stdout and exit with the same code. Needs `python3`.
use std::fs;
use std::process::{Command, Output};

/// What a program printed on stdout, and its exit code.
fn outcome(output: &Output) -> (String, Option<i32>) {
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        output.status.code(),
    )
}

#[test]
fn the_port_behaves_like_the_original() {
    let mut files: Vec<String> = fs::read_dir("data")
        .unwrap()
        .map(|entry| entry.unwrap().path().display().to_string())
        .collect();
    files.sort();
    files.push("data/missing.csv".to_owned());

    let mut different = Vec::new();
    for file in &files {
        let original = Command::new("python3")
            .args(["original/orders.py", file])
            .output()
            .expect("python3 must be installed to run this test");
        let port = Command::new(env!("CARGO_BIN_EXE_orders"))
            .arg(file)
            .output()
            .unwrap();
        if outcome(&original) != outcome(&port) {
            different.push(file.as_str());
        }
    }
    assert!(
        different.is_empty(),
        "{} of {} files differ: {:?}",
        different.len(),
        files.len(),
        different
    );
}
