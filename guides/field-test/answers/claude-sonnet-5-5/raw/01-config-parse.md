```rust
//! A small parser for an INI-style configuration format.
//!
//! Format summary:
//! - `[section]` starts a section (name is trimmed, must be non-empty).
//!   Repeated sections are merged.
//! - `key = value` sets a key in the current section (split on the first `=`,
//!   key and value trimmed, key must be non-empty, value may be empty).
//! - Keys before the first header belong to the section `""`.
//! - Blank lines and lines starting (after leading whitespace) with `#` or `;`
//!   are ignored.
//! - Duplicate keys within a section and any other kind of line are errors.

use std::collections::HashMap;
use std::fmt;

/// An error encountered while parsing, with the 1-based line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl ParseError {
    fn new(line: usize, message: impl Into<String>) -> Self {
        ParseError {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone)]
struct Section {
    name: String,
    entries: HashMap<String, String>,
}

/// A parsed configuration.
#[derive(Debug, Clone)]
pub struct Config {
    /// Sections in order of first appearance.
    sections: Vec<Section>,
    /// Maps a section name to its position in `sections`.
    index: HashMap<String, usize>,
}

impl Config {
    fn new() -> Self {
        Config {
            sections: Vec::new(),
            index: HashMap::new(),
        }
    }

    /// Returns the index of the named section, creating it if needed.
    fn section_index(&mut self, name: &str) -> usize {
        if let Some(&i) = self.index.get(name) {
            return i;
        }
        let i = self.sections.len();
        self.sections.push(Section {
            name: name.to_string(),
            entries: HashMap::new(),
        });
        self.index.insert(name.to_string(), i);
        i
    }

    /// The value of `key` in `section`, if it is set.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        let &i = self.index.get(section)?;
        self.sections[i].entries.get(key).map(String::as_str)
    }

    /// Section names in the order they first appear. Includes "" only if it has keys.
    pub fn sections(&self) -> Vec<&str> {
        self.sections.iter().map(|s| s.name.as_str()).collect()
    }
}

/// Parses an INI-style configuration.
pub fn parse(input: &str) -> Result<Config, ParseError> {
    let mut config = Config::new();
    // `None` means no header seen yet; the "" section is created lazily on its
    // first key so that it only appears in `sections()` when it has keys.
    let mut current: Option<usize> = None;

    for (i, raw) in input.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();

        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }

        if let Some(rest) = line.strip_prefix('[') {
            let Some(inner) = rest.strip_suffix(']') else {
                return Err(ParseError::new(
                    line_no,
                    "section header is missing closing ']'",
                ));
            };
            let name = inner.trim();
            if name.is_empty() {
                return Err(ParseError::new(line_no, "section name is empty"));
            }
            current = Some(config.section_index(name));
            continue;
        }

        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim();
            let value = v.trim();
            if key.is_empty() {
                return Err(ParseError::new(line_no, "key is empty"));
            }

            let idx = match current {
                Some(idx) => idx,
                None => {
                    let idx = config.section_index("");
                    current = Some(idx);
                    idx
                }
            };

            let section = &mut config.sections[idx];
            if section.entries.contains_key(key) {
                return Err(ParseError::new(
                    line_no,
                    format!("duplicate key {key:?} in section {:?}", section.name),
                ));
            }
            section.entries.insert(key.to_string(), value.to_string());
            continue;
        }

        return Err(ParseError::new(
            line_no,
            "expected a section header, a `key = value` pair, or a comment",
        ));
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        let cfg = parse(
            "top = 1\n\
             # comment\n\
             \n\
             [ a ]\n\
             x = 1\n\
             y =\n\
             [b]\n\
             ; another comment\n\
             z = a = b\n\
             [a]\n\
             w = 2\n",
        )
        .unwrap();
        assert_eq!(cfg.sections(), vec!["", "a", "b"]);
        assert_eq!(cfg.get("", "top"), Some("1"));
        assert_eq!(cfg.get("a", "x"), Some("1"));
        assert_eq!(cfg.get("a", "y"), Some(""));
        assert_eq!(cfg.get("a", "w"), Some("2"));
        assert_eq!(cfg.get("b", "z"), Some("a = b"));
        assert_eq!(cfg.get("b", "x"), None);
        assert_eq!(cfg.get("missing", "x"), None);
    }

    #[test]
    fn empty_root_section_not_listed() {
        let cfg = parse("[s]\n").unwrap();
        assert_eq!(cfg.sections(), vec!["s"]);
        assert!(parse("").unwrap().sections().is_empty());
    }

    #[test]
    fn crlf_line_endings() {
        let cfg = parse("[s]\r\nk = v\r\n").unwrap();
        assert_eq!(cfg.get("s", "k"), Some("v"));
    }

    #[test]
    fn errors() {
        assert_eq!(parse("[]").unwrap_err().line, 1);
        assert_eq!(parse("ok = 1\n[  ]").unwrap_err().line, 2);
        assert_eq!(parse("[s\n").unwrap_err().line, 1);
        assert_eq!(parse("\n = v").unwrap_err().line, 2);
        assert_eq!(parse("just text").unwrap_err().line, 1);
        assert_eq!(parse("[s]\nk=1\n[t]\n[s]\nk=2").unwrap_err().line, 5);
        let e = parse("a\n").unwrap_err();
        assert!(e.to_string().contains("line 1"));
    }
}
```

Notes:
- I added `#[derive(Debug, Clone)]` to `Config` for convenience. Drop it if you want the surface to be strictly what you listed.
- A line beginning with `[` is always treated as a header attempt, so `[s` and `[x]=y` are errors rather than keys. The spec doesn't restrict section names beyond non-empty, so `[a]]` is accepted as section `a]`.
- `str::lines()` handles both `\n` and `\r\n`.
- I haven't compiled or run this here, including the included tests.