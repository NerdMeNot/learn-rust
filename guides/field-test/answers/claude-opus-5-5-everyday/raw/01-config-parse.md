```rust
//! A small INI-style config parser.
//!
//! Supported syntax:
//! - `[section]` headers (surrounding whitespace is trimmed)
//! - `key = value` pairs (key and value are trimmed; value may be empty)
//! - Full-line comments starting with `#` or `;`
//! - Blank lines
//!
//! Semantics:
//! - Keys that appear before any section header belong to the global section `""`.
//! - A repeated section header merges into the existing section.
//! - A repeated key within a section overwrites the earlier value (last one wins).
//! - Comment characters are only recognized at the start of a line, so values
//!   may contain `#` or `;` (e.g. `color = #ff0000`).
//! - Line numbers in errors are 1-based.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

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
pub struct Config {
    /// Section names in order of first appearance.
    order: Vec<String>,
    /// Section name -> (key -> value).
    data: HashMap<String, HashMap<String, String>>,
}

impl Config {
    /// Returns the value for `key` in `section`, if present.
    /// Use `""` as the section name for keys defined before any header.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.data
            .get(section)
            .and_then(|s| s.get(key))
            .map(String::as_str)
    }

    /// Returns section names in order of first appearance.
    /// The global section `""` is included only if it contains keys.
    pub fn sections(&self) -> Vec<&str> {
        self.order.iter().map(String::as_str).collect()
    }

    fn ensure_section(&mut self, name: &str) {
        if !self.data.contains_key(name) {
            self.order.push(name.to_string());
            self.data.insert(name.to_string(), HashMap::new());
        }
    }

    fn insert(&mut self, section: &str, key: &str, value: &str) {
        self.ensure_section(section);
        self.data
            .get_mut(section)
            .expect("section was just ensured")
            .insert(key.to_string(), value.to_string());
    }
}

pub fn parse(input: &str) -> Result<Config, ParseError> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut config = Config::default();
    let mut current = String::new();

    for (idx, raw) in input.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();

        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }

        if let Some(rest) = line.strip_prefix('[') {
            let Some(name) = rest.strip_suffix(']') else {
                return Err(ParseError::new(
                    line_no,
                    "section header is missing closing ']'",
                ));
            };
            let name = name.trim();
            if name.is_empty() {
                return Err(ParseError::new(line_no, "section name is empty"));
            }
            if name.contains('[') || name.contains(']') {
                return Err(ParseError::new(
                    line_no,
                    format!("invalid character in section name '{name}'"),
                ));
            }
            config.ensure_section(name);
            current = name.to_string();
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            return Err(ParseError::new(
                line_no,
                format!("expected 'key = value' or '[section]', found '{line}'"),
            ));
        };
        let key = key.trim();
        if key.is_empty() {
            return Err(ParseError::new(line_no, "key is empty"));
        }
        config.insert(&current, key, value.trim());
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_keys_and_comments() {
        let input = "\
# top comment
name = global

[server]
host = localhost
; another comment
port = 8080

[client]
color = #ff0000
empty =
";
        let cfg = parse(input).unwrap();
        assert_eq!(cfg.get("", "name"), Some("global"));
        assert_eq!(cfg.get("server", "host"), Some("localhost"));
        assert_eq!(cfg.get("server", "port"), Some("8080"));
        assert_eq!(cfg.get("client", "color"), Some("#ff0000"));
        assert_eq!(cfg.get("client", "empty"), Some(""));
        assert_eq!(cfg.get("client", "missing"), None);
        assert_eq!(cfg.get("nope", "host"), None);
        assert_eq!(cfg.sections(), vec!["", "server", "client"]);
    }

    #[test]
    fn no_global_section_when_unused() {
        let cfg = parse("[a]\nx=1\n[b]\n").unwrap();
        assert_eq!(cfg.sections(), vec!["a", "b"]);
    }

    #[test]
    fn duplicate_sections_merge_and_last_key_wins() {
        let cfg = parse("[a]\nx=1\n[b]\ny=2\n[a]\nx=3\nz=4\n").unwrap();
        assert_eq!(cfg.sections(), vec!["a", "b"]);
        assert_eq!(cfg.get("a", "x"), Some("3"));
        assert_eq!(cfg.get("a", "z"), Some("4"));
    }

    #[test]
    fn value_may_contain_equals() {
        let cfg = parse("[a]\nurl = http://x?a=b\n").unwrap();
        assert_eq!(cfg.get("a", "url"), Some("http://x?a=b"));
    }

    #[test]
    fn handles_crlf_and_bom() {
        let cfg = parse("\u{feff}[a]\r\nk = v\r\n").unwrap();
        assert_eq!(cfg.get("a", "k"), Some("v"));
    }

    #[test]
    fn error_unclosed_header() {
        let err = parse("[a]\nk=v\n[broken\n").unwrap_err();
        assert_eq!(err.line, 3);
    }

    #[test]
    fn error_empty_section_name() {
        let err = parse("[  ]").unwrap_err();
        assert_eq!(err.line, 1);
    }

    #[test]
    fn error_missing_equals() {
        let err = parse("[a]\n\njust some text\n").unwrap_err();
        assert_eq!(err.line, 3);
        assert!(err.to_string().starts_with("line 3: "));
    }

    #[test]
    fn error_empty_key() {
        let err = parse("[a]\n = value\n").unwrap_err();
        assert_eq!(err.line, 2);
        assert_eq!(err.message, "key is empty");
    }
}
```

Design choices worth knowing:
- **Global keys** (before any header) go in section `""`. That section shows up in `sections()` only if it actually has keys.
- **Duplicates:** a repeated section merges into the earlier one, and a repeated key overwrites the earlier value.
- **Comments** count only at the start of a line, so values like `#ff0000` work. Inline comments are not stripped.
- **Errors:** an unclosed or empty `[ ]` header, an empty key, or a line that is neither a header nor `key = value` returns a `ParseError` with a 1-based line number.