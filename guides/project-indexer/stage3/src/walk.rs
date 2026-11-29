use std::{fs, io, path::Path, path::PathBuf, sync::mpsc::SyncSender};

/// Sends every file under `root` into `tx` as it finds them. The channel is bounded, so
/// when it is full `send` waits, and the walk never gets far ahead of the workers.
pub fn walk(root: &Path, tx: &SyncSender<PathBuf>) -> io::Result<()> {
    let mut dirs = vec![root.to_path_buf()];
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
