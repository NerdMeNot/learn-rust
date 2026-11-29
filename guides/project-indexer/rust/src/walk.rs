use std::{fs, io, path::PathBuf, sync::mpsc::SyncSender};

/// Sends every file under `root` into `tx` as it finds them. The channel is bounded, so
/// when it is full `send` waits, and the walk never gets far ahead of the workers.
pub fn walk(root: PathBuf, tx: SyncSender<PathBuf>) -> io::Result<()> {
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                dirs.push(path);
            } else if tx.send(path).is_err() {
                return Ok(()); // the receiver is gone: nobody wants more paths
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{path::Path, sync::mpsc};

    use super::*;

    #[test]
    fn finds_every_file_in_the_sample_tree() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("sample");
        let (tx, rx) = mpsc::sync_channel(16);
        walk(root.clone(), tx).unwrap();
        let mut found: Vec<String> = rx
            .iter()
            .map(|p| p.strip_prefix(&root).unwrap().to_string_lossy().into_owned())
            .collect();
        found.sort(); // the walk's order is the operating system's, so sort before comparing
        assert_eq!(found, ["a.txt", "b.txt", "notes/deep/empty.txt", "notes/todo.txt"]);
    }

    #[test]
    fn a_missing_directory_is_an_error() {
        let (tx, _rx) = mpsc::sync_channel(1);
        let err = walk("no/such/dir".into(), tx).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn the_walk_stops_when_nobody_is_listening() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("sample");
        let (tx, rx) = mpsc::sync_channel(0);
        drop(rx);
        walk(root, tx).unwrap(); // returns instead of waiting forever in `send`
    }
}
