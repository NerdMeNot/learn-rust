```rust
use std::collections::HashMap;
use std::collections::hash_map::Entry;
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

fn error(line: usize, message: impl Into<String>) -> ParseError {
    ParseError {
        line,
        message: message.into(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Config {
    /// Section names in the order they first appear.
    order: Vec<String>,
    /// Section name -> (key -> value).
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
}

pub fn parse(input: &str) -> Result<Config, ParseError> {
    let mut config = Config::default();
    let mut current = String::new();

    for (index, raw) in input.lines().enumerate() {
        let line_no = index + 1;
        let line = raw.trim();

        // Blank lines and comments (first non-space char is '#' or ';').
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }

        // Section header: `[name]`.
        if let Some(rest) = line.strip_prefix('[') {
            let name = match rest.strip_suffix(']') {
                Some(name) => name.trim(),
                None => return Err(error(line_no, "unterminated section header, expected `]`")),
            };
            if name.is_empty() {
                return Err(error(line_no, "section name must not be empty"));
            }

            current = name.to_string();
            if !config.sections.contains_key(&current) {
                config.sections.insert(current.clone(), HashMap::new());
                config.order.push(current.clone());
            }
            continue;
        }

        // Key/value pair: `key = value`, split on the first `=`.
        let Some((raw_key, raw_value)) = line.split_once('=') else {
            return Err(error(
                line_no,
                "expected a section header `[name]`, a `key = value` pair, or a comment",
            ));
        };

        let key = raw_key.trim();
        if key.is_empty() {
            return Err(error(line_no, "key must not be empty"));
        }
        let value = raw_value.trim();

        let entries = match config.sections.entry(current.clone()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                config.order.push(current.clone());
                entry.insert(HashMap::new())
            }
        };

        if entries.contains_key(key) {
            return Err(error(
                line_no,
                format!("duplicate key `{key}` in section `[{current}]`"),
            ));
        }
        entries.insert(key.to_string(), value.to_string());
    }

    Ok(config)
}
```