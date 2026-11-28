```rust
//! A small INI-style configuration parser.
//!
//! Supported syntax:
//! - `[section]` headers
//! - `key = value` pairs (the first `=` separates key and value)
//! - Full-line comments starting with `#` or `;`
//! - Blank lines
//!
//! Keys that appear before any section header are stored in the
//! unnamed section `""`.

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    /// Section names in order of first appearance.
    order: Vec<String>,
    sections: HashMap<String, HashMap<String, String>>,
}

impl Config {
    /// Returns the value for `key` in `section`, if present.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections.get(section)?.get(key).map(String::as_str)
    }

    /// Returns all section names in the order they first appeared.
    /// The unnamed section `""` is included only if it has keys.
    pub fn sections(&self) -> Vec<&str> {
        self.order.iter().map(String::as_str).collect()
    }

    fn ensure_section(&mut self, name: &str) -> &mut HashMap<String, String> {
        if !self.sections.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.sections.entry(name.to_string()).or_default()
    }
}

/// Parses INI-formatted text into a [`Config`].
///
/// Duplicate keys within a section keep the last value. Repeated section
/// headers add to the existing section rather than replacing it.
pub fn parse(input: &str) -> Result<Config, ParseError> {
    let mut config = Config::default();
    let mut current = String::new();

    for (idx, raw) in input.lines().enumerate() {
        let line_no = idx + 1;
        let err = |message: &str| ParseError {
            line: line_no,
            message: message.to_string(),
        };

        let line = raw.trim();

        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }

        if let Some(rest) = line.strip_prefix('[') {
            let name = rest
                .strip_suffix(']')
                .ok_or_else(|| err("unterminated section header, expected `]`"))?
                .trim();
            if name.is_empty() {
                return Err(err("empty section name"));
            }
            current = name.to_string();
            config.ensure_section(&current);
            continue;
        }

        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| err("expected `key = value`, `[section]`, or a comment"))?;

        let key = key.trim();
        if key.is_empty() {
            return Err(err("empty key name"));
        }

        config
            .ensure_section(&current)
            .insert(key.to_string(), value.trim().to_string());
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_and_keys() {
        let cfg = parse("[db]\nhost = localhost\nport=5432\n\n[app]\nname = demo\n").unwrap();
        assert_eq!(cfg.get("db", "host"), Some("localhost"));
        assert_eq!(cfg.get("db", "port"), Some("5432"));
        assert_eq!(cfg.get("app", "name"), Some("demo"));
        assert_eq!(cfg.get("app", "missing"), None);
        assert_eq!(cfg.get("nope", "host"), None);
        assert_eq!(cfg.sections(), vec!["db", "app"]);
    }

    #[test]
    fn skips_comments_and_blank_lines() {
        let input = "# hash comment\n; semi comment\n\n[s]\n  # indented comment\nk = v\n";
        let cfg = parse(input).unwrap();
        assert_eq!(cfg.get("s", "k"), Some("v"));
        assert_eq!(cfg.sections(), vec!["s"]);
    }

    #[test]
    fn value_may_contain_equals_and_comment_chars() {
        let cfg = parse("[s]\nexpr = a=b # not a comment\n").unwrap();
        assert_eq!(cfg.get("s", "expr"), Some("a=b # not a comment"));
    }

    #[test]
    fn top_level_keys_use_empty_section() {
        let cfg = parse("root = yes\n[s]\nk = v\n").unwrap();
        assert_eq!(cfg.get("", "root"), Some("yes"));
        assert_eq!(cfg.sections(), vec!["", "s"]);
    }

    #[test]
    fn duplicate_keys_keep_last_value() {
        let cfg = parse("[s]\nk = 1\nk = 2\n").unwrap();
        assert_eq!(cfg.get("s", "k"), Some("2"));
    }

    #[test]
    fn handles_crlf_line_endings() {
        let cfg = parse("[s]\r\nk = v\r\n").unwrap();
        assert_eq!(cfg.get("s", "k"), Some("v"));
    }

    #[test]
    fn error_reports_line_number() {
        let err = parse("a = 1\n\n[unterminated\n").unwrap_err();
        assert_eq!(err.line, 3);
        assert!(err.to_string().starts_with("line 3: "));
    }

    #[test]
    fn missing_equals_is_an_error() {
        let err = parse("[s]\njust some text\n").unwrap_err();
        assert_eq!(err.line, 2);
    }

    #[test]
    fn empty_section_and_key_are_errors() {
        assert_eq!(parse("[ ]\n").unwrap_err().line, 1);
        assert_eq!(parse("[s]\n = v\n").unwrap_err().line, 2);
    }
}
```

Choices I made where the spec was open:
- Comments must start a line. Inline `# ...` after a value is kept as part of the value, since `#` can appear in legitimate values.
- Keys before any header go in the `""` section, which `sections()` lists only if it has keys.
- A repeated duplicate key keeps the last value, and a repeated section header adds to the existing section.

I haven't compiled or run this, so the tests are unverified.