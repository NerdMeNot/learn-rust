```rust
//! A small INI-style configuration parser.
//!
//! Supported syntax:
//!
//! - `[section]` headers
//! - `key = value` lines (whitespace around the key and value is trimmed)
//! - Full-line comments starting with `#` or `;`
//! - Blank lines
//!
//! Behaviour worth knowing:
//!
//! - Keys that appear before any section header are stored in a global
//!   section, reachable with `config.get("", key)`. It is not listed by
//!   [`Config::sections`].
//! - A section header that appears more than once is merged into one section.
//! - A key that appears more than once in a section takes the last value.
//! - Inline comments are not supported on `key = value` lines, so values may
//!   contain `#` and `;`. A comment may follow a section header.
//! - Section names and keys are case-sensitive. Values are not unquoted.

use std::collections::HashMap;
use std::fmt;

/// An error produced while parsing, with the 1-based line number it occurred on.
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

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Section {
    name: String,
    entries: HashMap<String, String>,
}

/// A parsed configuration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    /// Keys that appear before any section header.
    global: HashMap<String, String>,
    /// Named sections, in order of first appearance.
    sections: Vec<Section>,
    /// Section name -> index into `sections`.
    index: HashMap<String, usize>,
}

impl Config {
    /// Returns the value for `key` in `section`, if present.
    ///
    /// Pass `""` as the section to look up keys defined before any header.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        let entries = if section.is_empty() {
            &self.global
        } else {
            &self.sections[*self.index.get(section)?].entries
        };
        entries.get(key).map(String::as_str)
    }

    /// Returns the names of all declared sections, in order of first appearance.
    pub fn sections(&self) -> Vec<&str> {
        self.sections.iter().map(|s| s.name.as_str()).collect()
    }
}

fn is_comment(s: &str) -> bool {
    s.starts_with('#') || s.starts_with(';')
}

/// Parses INI-style text into a [`Config`].
pub fn parse(input: &str) -> Result<Config, ParseError> {
    // Tolerate a UTF-8 byte order mark at the start of the input.
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);

    let mut config = Config::default();
    let mut current: Option<usize> = None;

    for (i, raw) in input.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();

        if line.is_empty() || is_comment(line) {
            continue;
        }

        if let Some(rest) = line.strip_prefix('[') {
            let Some((name, trailing)) = rest.split_once(']') else {
                return Err(ParseError::new(
                    line_no,
                    "missing closing `]` in section header",
                ));
            };

            let name = name.trim();
            if name.is_empty() {
                return Err(ParseError::new(line_no, "empty section name"));
            }

            let trailing = trailing.trim_start();
            if !trailing.is_empty() && !is_comment(trailing) {
                return Err(ParseError::new(
                    line_no,
                    format!("unexpected text after section header: `{trailing}`"),
                ));
            }

            let idx = match config.index.get(name) {
                Some(&idx) => idx,
                None => {
                    let idx = config.sections.len();
                    config.sections.push(Section {
                        name: name.to_string(),
                        entries: HashMap::new(),
                    });
                    config.index.insert(name.to_string(), idx);
                    idx
                }
            };
            current = Some(idx);
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            return Err(ParseError::new(
                line_no,
                "expected `[section]` or `key = value`",
            ));
        };

        let key = key.trim();
        if key.is_empty() {
            return Err(ParseError::new(line_no, "empty key"));
        }
        let value = value.trim();

        let entries = match current {
            Some(idx) => &mut config.sections[idx].entries,
            None => &mut config.global,
        };
        entries.insert(key.to_string(), value.to_string());
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_keys_and_comments() {
        let cfg = parse(
            "# leading comment\n\
             top = level\n\
             \n\
             [server]\n\
             host = example.com\n\
             ; another comment\n\
             port=8080\n\
             \n\
             [client] # trailing comment\n\
             url = http://example.com/a=b#frag\n\
             empty =\n",
        )
        .unwrap();

        assert_eq!(cfg.sections(), vec!["server", "client"]);
        assert_eq!(cfg.get("", "top"), Some("level"));
        assert_eq!(cfg.get("server", "host"), Some("example.com"));
        assert_eq!(cfg.get("server", "port"), Some("8080"));
        assert_eq!(cfg.get("client", "url"), Some("http://example.com/a=b#frag"));
        assert_eq!(cfg.get("client", "empty"), Some(""));
        assert_eq!(cfg.get("server", "missing"), None);
        assert_eq!(cfg.get("missing", "host"), None);
    }

    #[test]
    fn merges_repeated_sections_and_last_key_wins() {
        let cfg = parse("[a]\nx = 1\n[b]\ny = 2\n[a]\nx = 3\nz = 4\n").unwrap();
        assert_eq!(cfg.sections(), vec!["a", "b"]);
        assert_eq!(cfg.get("a", "x"), Some("3"));
        assert_eq!(cfg.get("a", "z"), Some("4"));
    }

    #[test]
    fn handles_crlf_and_empty_input() {
        let cfg = parse("[a]\r\nk = v\r\n").unwrap();
        assert_eq!(cfg.get("a", "k"), Some("v"));
        assert!(parse("").unwrap().sections().is_empty());
    }

    #[test]
    fn reports_line_numbers() {
        assert_eq!(parse("[a]\nk = v\nnot a pair\n").unwrap_err().line, 3);
        assert_eq!(parse("\n[unclosed\n").unwrap_err().line, 2);
        assert_eq!(parse("[]\n").unwrap_err().line, 1);
        assert_eq!(parse("[a] junk\n").unwrap_err().line, 1);
        assert_eq!(parse("[a]\n\n\n = v\n").unwrap_err().line, 4);
    }

    #[test]
    fn error_display_includes_line() {
        let err = parse("oops").unwrap_err();
        assert_eq!(err.to_string(), format!("line 1: {}", err.message));
    }
}
```

I have not compiled this or run the tests here. Where your spec was silent I made these choices, which are also documented at the top of the file:

- **Keys before any header:** they are accepted and readable with `get("", key)`, but `sections()` does not list that global section.
- **Duplicates:** repeated section headers merge into one section, and a repeated key takes the last value rather than raising an error.
- **Inline comments:** `#` and `;` only start a comment at the beginning of a line (or after a section header), so values can contain those characters.
- **Values:** they are trimmed of surrounding whitespace but quotes are left as written.