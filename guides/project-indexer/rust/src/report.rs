use std::{
    collections::{BTreeMap, HashMap},
    io,
    path::PathBuf,
};

use crate::index::{FileIndex, FileStats};

/// Everything the indexer found. A `BTreeMap` keeps its keys sorted, so the order of the
/// rows never depends on which file finished first.
#[derive(Debug, Default)]
pub struct Index {
    pub files: BTreeMap<PathBuf, io::Result<FileStats>>,
    pub words: HashMap<String, usize>,
}

impl Index {
    /// Adds one file's result. A failed file gets a row; its words were never read.
    pub fn add(mut self, path: PathBuf, result: io::Result<FileIndex>) -> Index {
        match result {
            Ok(file) => {
                for (word, n) in file.words {
                    *self.words.entry(word).or_insert(0) += n;
                }
                self.files.insert(path, Ok(file.stats));
            }
            Err(e) => {
                self.files.insert(path, Err(e));
            }
        }
        self
    }

    /// Combines two indexes of different files.
    pub fn merge(mut self, other: Index) -> Index {
        self.files.extend(other.files);
        for (word, n) in other.words {
            *self.words.entry(word).or_insert(0) += n;
        }
        self
    }
}

/// The `n` most common words, most common first; ties in alphabetical order.
pub fn top_words(words: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
    let mut all: Vec<(&str, usize)> = words.iter().map(|(w, &c)| (w.as_str(), c)).collect();
    all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    all.truncate(n);
    all
}

/// One line per file in path order, a total, and the five most common words. Also
/// returns how many files failed.
pub fn render(index: &Index) -> (String, usize) {
    let mut out = format!("{:<30} {:>5} {:>6} {:>7}\n", "file", "lines", "words", "bytes");
    let (mut total, mut files, mut failed) = (FileStats::default(), 0, 0);
    for (path, result) in &index.files {
        let name = path.to_string_lossy();
        match result {
            Ok(s) => {
                out += &format!("{name:<30} {:>5} {:>6} {:>7}\n", s.lines, s.words, s.bytes);
                total.lines += s.lines;
                total.words += s.words;
                total.bytes += s.bytes;
                files += 1;
            }
            Err(e) => {
                out += &format!("{name:<30} error: {e}\n");
                failed += 1;
            }
        }
    }
    out += &format!(
        "{files} files, {} lines, {} words, {} bytes",
        total.lines, total.words, total.bytes
    );
    if failed > 0 {
        out += &format!(", {failed} failed");
    }
    out += &format!("\n{} different words. Most common:", index.words.len());
    for (word, n) in top_words(&index.words, 5) {
        out += &format!(" {word} {n},");
    }
    out.pop();
    out.push('\n');
    (out, failed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::count;

    #[test]
    fn rows_come_out_in_path_order_and_failures_are_counted() {
        let index = Index::default()
            .add("b.txt".into(), Ok(count("fox fox\n")))
            .add("a.txt".into(), Err(io::Error::new(io::ErrorKind::NotFound, "gone")));
        let (text, failed) = render(&index);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(failed, 1);
        assert!(lines[1].starts_with("a.txt"), "{text}");
        assert!(lines[2].starts_with("b.txt"), "{text}");
        assert_eq!(lines[3], "1 files, 1 lines, 2 words, 8 bytes, 1 failed");
        assert_eq!(lines[4], "1 different words. Most common: fox 2");
    }

    #[test]
    fn merging_adds_up_the_words() {
        let a = Index::default().add("a".into(), Ok(count("the fox")));
        let b = Index::default().add("b".into(), Ok(count("the dog")));
        let both = a.merge(b);
        assert_eq!(both.files.len(), 2);
        assert_eq!(top_words(&both.words, 2), [("the", 2), ("dog", 1)]);
    }
}
