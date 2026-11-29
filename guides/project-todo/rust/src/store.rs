//! Reading the list from a JSON file and writing it back.
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::List;

/// A file that does not exist yet is an empty list; any other problem is an error.
pub fn load(path: &Path) -> Result<List> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(List::default()),
        Err(e) => return Err(e).with_context(|| format!("could not read {}", path.display())),
    };
    serde_json::from_str(&text)
        .with_context(|| format!("{} is not a valid to-do file", path.display()))
}

/// Write the whole list to `<path>.tmp`, flush it to the disk, then rename it over `path`.
///
/// A reader sees the old file or the new one, never half of one.
pub fn save(list: &List, path: &Path) -> Result<()> {
    let tmp = sibling(path, ".tmp");
    let json = serde_json::to_string_pretty(list)? + "\n";
    let mut file =
        File::create(&tmp).with_context(|| format!("could not create {}", tmp.display()))?;
    file.write_all(json.as_bytes())
        .and_then(|()| file.sync_all())
        .with_context(|| format!("could not write {}", tmp.display()))?;
    fs::rename(&tmp, path).with_context(|| format!("could not replace {}", path.display()))?;
    Ok(())
}

/// Wait until no other `todo` holds the list, then hold it until the returned file is dropped.
///
/// The lock is on `<path>.lock`, not on the list itself: `save` replaces the list's file,
/// and a lock on the old file would not stop anyone opening the new one.
pub fn lock(path: &Path) -> Result<File> {
    let lock_path = sibling(path, ".lock");
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_path)
        .with_context(|| format!("could not open {}", lock_path.display()))?;
    file.lock()
        .with_context(|| format!("could not lock {}", lock_path.display()))?;
    Ok(file)
}

/// `todo.json` with `suffix` added: `todo.json.tmp`, `todo.json.lock`.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder under the system temp dir, removed again when dropped.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("todo-{}-{name}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
        fn file(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_saved_list_loads_back_equal() {
        let dir = TempDir::new("round-trip");
        let path = dir.file("todo.json");
        let mut list = List::default();
        list.add("write the page", 1).unwrap();
        list.add("run the tests", 2).unwrap();
        list.complete(1).unwrap();
        save(&list, &path).unwrap();
        assert_eq!(load(&path).unwrap(), list);
        assert!(!dir.file("todo.json.tmp").exists());
    }

    #[test]
    fn a_missing_file_is_an_empty_list() {
        let dir = TempDir::new("missing");
        assert_eq!(load(&dir.file("nope.json")).unwrap(), List::default());
    }

    #[test]
    fn garbage_is_an_error_that_names_the_file() {
        let dir = TempDir::new("garbage");
        let path = dir.file("bad.json");
        fs::write(&path, "{oops").unwrap();
        let message = format!("{:#}", load(&path).unwrap_err());
        assert!(
            message.contains("bad.json is not a valid to-do file"),
            "{message}"
        );
    }

    #[test]
    fn a_second_lock_has_to_wait_for_the_first() {
        let dir = TempDir::new("lock");
        let path = dir.file("todo.json");
        let held = lock(&path).unwrap();
        let other = File::open(dir.file("todo.json.lock")).unwrap();
        assert!(matches!(
            other.try_lock(),
            Err(fs::TryLockError::WouldBlock)
        ));
        drop(held);
        assert!(other.try_lock().is_ok());
    }
}
