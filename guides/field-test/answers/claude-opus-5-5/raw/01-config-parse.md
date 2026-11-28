```rust
//! A small parser for an INI-style configuration format.
//!
//! Format summary:
//! - `[section]` starts (or re-opens) a section; the name is trimmed and must not be empty.
//! - `key = value` sets a key in the current section, splitting on the first `=`.
//!   Key and value are trimmed; the key must not be empty, the value may be.
//! - Keys before the first section header belong to the section `""`.
//! - Blank lines and lines whose first non-whitespace character is `#` or `;` are ignored.
//! - Setting the same key twice in the same section is an error.
//! - Any other line is an error.

use std::collections::HashMap;
use std::fmt;

/// An error encountered while parsing, with the 1-based line number where it occurred.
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

#[derive(Debug, Default)]
struct Section {
    name: String,
    entries: HashMap<String, String>,
}

/// A parsed configuration.
#[derive(Debug, Default)]
pub struct Config {
    /// Sections in order of first appearance.
    sections: Vec<Section>,
    /// Section name -> index into `sections`.
    index: HashMap<String, usize>,
}

impl Config {
    /// The value of `key` in `section`, if it is set.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        let &idx = self.index.get(section)?;
        self.sections[idx].entries.get(key).map(String::as_str)
    }

    /// Section names in the order they first appear. Includes "" only if it has keys.
    pub fn sections(&self) -> Vec<&str> {
        self.sections
            .iter()
            .filter(|s| !(s.name.is_empty() && s.entries.is_empty()))
            .map(|s| s.name.as_str())
            .collect()
    }

    /// Returns the index of the named section, creating it if needed.
    fn section_index(&mut self, name: &str) -> usize {
        if let Some(&idx) = self.index.get(name) {
            return idx;
        }
        let idx = self.sections.len();
        self.sections.push(Section {
            name: name.to_string(),
            entries: HashMap::new(),
        });
        self.index.insert(name.to_string(), idx);
        idx
    }
}

/// Parses `input` into a [`Config`].
pub fn parse(input: &str) -> Result<Config, ParseError> {
    let mut config = Config::default();
    // Lazily created, so "" only exists if keys appear before the first header.
    let mut current: Option<usize> = None;

    // Tolerate a leading UTF-8 byte-order mark.
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);

    for (i, raw) in input.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();

        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }

        if let Some(inner) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let name = inner.trim();
            if name.is_empty() {
                return Err(ParseError::new(line_no, "section name must not be empty"));
            }
            current = Some(config.section_index(name));
            continue;
        }

        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let value = value.trim();
            if key.is_empty() {
                return Err(ParseError::new(line_no, "key must not be empty"));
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
            "expected a section header, a `key = value` pair, a comment, or a blank line",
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
             ; another\n\
             \n\
             [ server ]\n\
             host = example.com \n\
             empty =\n\
             url = a=b=c\n\
             [client]\n\
             [server]\n\
             port=8080\n",
        )
        .unwrap();
        assert_eq!(cfg.get("", "top"), Some("1"));
        assert_eq!(cfg.get("server", "host"), Some("example.com"));
        assert_eq!(cfg.get("server", "empty"), Some(""));
        assert_eq!(cfg.get("server", "url"), Some("a=b=c"));
        assert_eq!(cfg.get("server", "port"), Some("8080"));
        assert_eq!(cfg.get("server", "missing"), None);
        assert_eq!(cfg.get("nope", "host"), None);
        assert_eq!(cfg.sections(), vec!["", "server", "client"]);
    }

    #[test]
    fn no_root_section_without_keys() {
        let cfg = parse("[a]\nx = 1\n").unwrap();
        assert_eq!(cfg.sections(), vec!["a"]);
        assert_eq!(parse("").unwrap().sections(), Vec::<&str>::new());
    }

    #[test]
    fn crlf() {
        let cfg = parse("[a]\r\nx = 1\r\n").unwrap();
        assert_eq!(cfg.get("a", "x"), Some("1"));
    }

    #[test]
    fn errors() {
        let e = parse("[a]\nx=1\n\nx = 2\n").unwrap_err();
        assert_eq!(e.line, 4);
        assert!(e.to_string().contains("line 4"));

        // Duplicate across a re-opened section.
        assert_eq!(parse("[a]\nx=1\n[b]\n[a]\nx=2").unwrap_err().line, 5);

        assert_eq!(parse("[ ]").unwrap_err().line, 1);
        assert_eq!(parse("ok=1\n = v").unwrap_err().line, 2);
        assert_eq!(parse("ok=1\njunk").unwrap_err().line, 2);
        assert_eq!(parse("[unterminated").unwrap_err().line, 1);
    }

    #[test]
    fn same_key_in_different_sections_is_fine() {
        let cfg = parse("x=0\n[a]\nx=1\n[b]\nx=2").unwrap();
        assert_eq!(cfg.get("", "x"), Some("0"));
        assert_eq!(cfg.get("a", "x"), Some("1"));
        assert_eq!(cfg.get("b", "x"), Some("2"));
    }
}
```