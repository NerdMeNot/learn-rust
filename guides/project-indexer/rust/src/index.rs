use std::{collections::HashMap, fs, io, path::Path};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FileStats {
    pub lines: usize,
    pub words: usize,
    pub bytes: usize,
}

/// One file's counts, and how often each word appears in it.
#[derive(Debug, Default)]
pub struct FileIndex {
    pub stats: FileStats,
    pub words: HashMap<String, usize>,
}

/// The words of `text`: runs of letters and digits, lowercased. "Fox," and "fox" are one word.
pub fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase)
}

pub fn count(text: &str) -> FileIndex {
    let mut index = FileIndex::default();
    for word in words(text) {
        *index.words.entry(word).or_insert(0) += 1;
        index.stats.words += 1;
    }
    index.stats.lines = text.lines().count();
    index.stats.bytes = text.len();
    index
}

/// Reads one file and counts it. A file that is not UTF-8 is an error, not a panic.
pub fn index_file(path: &Path) -> io::Result<FileIndex> {
    let text = fs::read_to_string(path)?;
    Ok(count(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines_words_and_bytes() {
        let index = count("one two\nthree\n");
        assert_eq!(index.stats, FileStats { lines: 2, words: 3, bytes: 14 });
    }

    #[test]
    fn empty_text_is_all_zero() {
        let index = count("");
        assert_eq!(index.stats, FileStats::default());
        assert!(index.words.is_empty());
    }

    #[test]
    fn words_ignore_case_and_punctuation() {
        let index = count("The fox, the FOX; the end.");
        assert_eq!(index.words["the"], 3);
        assert_eq!(index.words["fox"], 2);
        assert_eq!(index.stats.words, 6);
    }

    #[test]
    fn a_missing_file_is_a_not_found_error() {
        let err = index_file(Path::new("no/such/file")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }
}
