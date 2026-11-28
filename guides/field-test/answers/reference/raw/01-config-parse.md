```rust
//! A parser for a small INI-style config format.

use std::collections::HashMap;
use std::fmt;

/// A line that is not valid, and why.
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

/// The parsed sections and their keys.
#[derive(Debug, Default)]
pub struct Config {
    order: Vec<String>,
    sections: HashMap<String, HashMap<String, String>>,
}

impl Config {
    /// The value of `key` in `section`, if it is set.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections.get(section)?.get(key).map(String::as_str)
    }

    /// Section names in the order they first appear. Includes "" only if it has keys.
    pub fn sections(&self) -> Vec<&str> {
        self.order.iter().map(String::as_str).collect()
    }

    fn section_mut(&mut self, name: &str) -> &mut HashMap<String, String> {
        if !self.sections.contains_key(name) {
            self.order.push(name.to_owned());
        }
        self.sections.entry(name.to_owned()).or_default()
    }
}

pub fn parse(input: &str) -> Result<Config, ParseError> {
    let mut config = Config::default();
    let mut current = String::new();
    for (index, raw) in input.lines().enumerate() {
        let line_no = index + 1;
        let error = |message: String| ParseError {
            line: line_no,
            message,
        };
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let name = rest
                .strip_suffix(']')
                .ok_or_else(|| error("section header has no closing `]`".to_owned()))?
                .trim();
            if name.is_empty() {
                return Err(error("section name is empty".to_owned()));
            }
            config.section_mut(name);
            name.clone_into(&mut current);
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| error("expected `key = value` or `[section]`".to_owned()))?;
        let key = key.trim();
        if key.is_empty() {
            return Err(error("key is empty".to_owned()));
        }
        let section = config.section_mut(&current);
        if section.contains_key(key) {
            return Err(error(format!("`{key}` is already set in this section")));
        }
        section.insert(key.to_owned(), value.trim().to_owned());
    }
    Ok(config)
}
```
