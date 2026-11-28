```rust
//! A small INI-style configuration parser.
//!
//! Supported syntax:
//!
//! - `[section]` headers (surrounding whitespace inside the brackets is trimmed)
//! - `key = value` pairs (key and value are trimmed; the value may be empty
//!   and may itself contain `=`)
//! - Full-line comments starting with `#` or `;`
//! - Blank lines
//!
//! Behavior notes:
//!
//! - Keys that appear before any section header belong to the unnamed global
//!   section, which is addressed as `""`. It is listed by [`Config::sections`]
//!   only if it actually contains keys.
//! - Inline comments are only recognized after a section header
//!   (`[db] # comment`). In `key = value` lines, `#` and `;` are part of the
//!   value, so values like URLs or color codes work.
//! - Repeated section headers merge into the same section. A repeated key
//!   overwrites the earlier value.
//! - Line numbers in errors are 1-based.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

/// An error encountered while parsing, tagged with the 1-based line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl ParseError {
    fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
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

impl Error for ParseError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Section {
    name: String,
    entries: HashMap<String, String>,
}

/// A parsed configuration. Sections keep the order of their first appearance.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    sections: Vec<Section>,
    index: HashMap<String, usize>,
}

impl Config {
    /// Returns the value for `key` in `section`, if present.
    ///
    /// Use `""` as the section name for keys defined before any header.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.index
            .get(section)
            .and_then(|&i| self.sections[i].entries.get(key))
            .map(String::as_str)
    }

    /// Returns section names in order of first appearance.
    pub fn sections(&self) -> Vec<&str> {
        self.sections.iter().map(|s| s.name.as_str()).collect()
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
}

fn is_comment(s: &str) -> bool {
    s.starts_with('#') || s.starts_with(';')
}

/// Parses INI-style text into a [`Config`].
pub fn parse(input: &str) -> Result<Config, ParseError> {
    // Tolerate a UTF-8 byte-order mark at the start of the input.
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);

    let mut config = Config::default();
    let mut current: Option<usize> = None;

    for (idx, raw) in input.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();

        if line.is_empty() || is_comment(line) {
            continue;
        }

        if let Some(rest) = line.strip_prefix('[') {
            let Some(end) = rest.find(']') else {
                return Err(ParseError::new(
                    line_no,
                    "unterminated section header: missing ']'",
                ));
            };

            let name = rest[..end].trim();
            let trailing = rest[end + 1..].trim();

            if !trailing.is_empty() && !is_comment(trailing) {
                return Err(ParseError::new(
                    line_no,
                    format!("unexpected text after section header: {trailing:?}"),
                ));
            }
            if name.is_empty() {
                return Err(ParseError::new(line_no, "empty section name"));
            }

            current = Some(config.section_index(name));
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            return Err(ParseError::new(
                line_no,
                format!("expected `key = value`, `[section]`, or a comment, found {line:?}"),
            ));
        };

        let key = key.trim();
        if key.is_empty() {
            return Err(ParseError::new(line_no, "empty key"));
        }

        let section = match current {
            Some(i) => i,
            None => {
                let i = config.section_index("");
                current = Some(i);
                i
            }
        };

        config.sections[section]
            .entries
            .insert(key.to_string(), value.trim().to_string());
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_and_keys() {
        let cfg = parse(
            "# top comment\n\
             [server]\n\
             host = example.com\n\
             port=8080\n\
             \n\
             ; another comment\n\
             [ database ]\n\
             url = postgres://u:p@h/db?x=1#frag\n",
        )
        .unwrap();

        assert_eq!(cfg.sections(), vec!["server", "database"]);
        assert_eq!(cfg.get("server", "host"), Some("example.com"));
        assert_eq!(cfg.get("server", "port"), Some("8080"));
        assert_eq!(
            cfg.get("database", "url"),
            Some("postgres://u:p@h/db?x=1#frag")
        );
        assert_eq!(cfg.get("server", "missing"), None);
        assert_eq!(cfg.get("missing", "host"), None);
    }

    #[test]
    fn global_keys_and_empty_values() {
        let cfg = parse("name = demo\nempty =\n[a]\nk = v\n").unwrap();
        assert_eq!(cfg.sections(), vec!["", "a"]);
        assert_eq!(cfg.get("", "name"), Some("demo"));
        assert_eq!(cfg.get("", "empty"), Some(""));
    }

    #[test]
    fn duplicate_sections_merge_and_keys_overwrite() {
        let cfg = parse("[a]\nx = 1\n[b]\n[a]\nx = 2\ny = 3\n").unwrap();
        assert_eq!(cfg.sections(), vec!["a", "b"]);
        assert_eq!(cfg.get("a", "x"), Some("2"));
        assert_eq!(cfg.get("a", "y"), Some("3"));
    }

    #[test]
    fn handles_crlf_bom_and_header_comments() {
        let cfg = parse("\u{feff}[s] # note\r\nk = v\r\n").unwrap();
        assert_eq!(cfg.get("s", "k"), Some("v"));
    }

    #[test]
    fn errors_report_line_numbers() {
        let err = parse("[ok]\nk = v\n[broken\n").unwrap_err();
        assert_eq!(err.line, 3);
        assert_eq!(err.to_string(), "line 3: unterminated section header: missing ']'");

        assert_eq!(parse("\n\n[]\n").unwrap_err().line, 3);
        assert_eq!(parse("[a]\n= v\n").unwrap_err().line, 2);
        assert_eq!(parse("[a]\njust text\n").unwrap_err().line, 2);
        assert_eq!(parse("[a] junk\n").unwrap_err().line, 1);
    }

    #[test]
    fn error_trait_is_implemented() {
        let err: Box<dyn Error> = Box::new(parse("oops").unwrap_err());
        assert_eq!(err.to_string(), "line 1: expected `key = value`, `[section]`, or a comment, found \"oops\"");
    }
}
```

A few behavior choices I made that you might want to change:

- **Keys before any header** go into a global section named `""`. Read them with `cfg.get("", "key")`.
- **`#` and `;` inside values** are kept as part of the value, so `url = http://x/#a` works. Comments after a value are not stripped. Comments after a section header are allowed.
- **Duplicates.** A repeated `[section]` merges into the earlier one, and a repeated key keeps the last value. If you'd rather treat either of these as an error, add a check where the section index is looked up or where the entry is inserted.