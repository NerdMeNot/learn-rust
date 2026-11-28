```rust
//! A small parser for an INI-style configuration format.
//!
//! - `[section]` starts a section (name trimmed, must not be empty). A section
//!   may appear more than once; its keys are merged into the same section.
//! - `key = value` sets a key in the current section. The line is split on the
//!   first `=`; key and value are trimmed. The key must not be empty.
//! - Keys before the first section header belong to the section `""`.
//! - Blank lines and lines whose first non-space character is `#` or `;` are
//!   ignored.
//! - Setting the same key twice in the same section is an error.
//! - Any other line is an error.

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

#[derive(Debug, Clone)]
struct Section {
    name: String,
    entries: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Sections in order of first appearance. Index 0 is always the unnamed
    /// section `""`, which may be empty.
    sections: Vec<Section>,
    /// Section name -> index into `sections`.
    index: HashMap<String, usize>,
}

impl Config {
    fn new() -> Self {
        Config {
            sections: vec![Section {
                name: String::new(),
                entries: HashMap::new(),
            }],
            index: HashMap::from([(String::new(), 0)]),
        }
    }

    /// Returns the index of the section called `name`, creating it if needed.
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
        self.sections
            .iter()
            .filter(|s| !s.name.is_empty() || !s.entries.is_empty())
            .map(|s| s.name.as_str())
            .collect()
    }
}

pub fn parse(input: &str) -> Result<Config, ParseError> {
    let error = |line: usize, message: String| ParseError { line, message };

    // Tolerate a leading UTF-8 byte order mark.
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);

    let mut config = Config::new();
    let mut current = 0; // index of the current section; starts at ""

    for (i, raw) in input.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();

        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }

        // A line starting with `[` is always treated as a section header.
        if let Some(rest) = line.strip_prefix('[') {
            let Some(name) = rest.strip_suffix(']') else {
                return Err(error(
                    line_no,
                    "section header must end with `]`".to_string(),
                ));
            };
            let name = name.trim();
            if name.is_empty() {
                return Err(error(line_no, "section name must not be empty".to_string()));
            }
            current = config.section_index(name);
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            return Err(error(
                line_no,
                "expected `[section]`, `key = value`, or a comment".to_string(),
            ));
        };
        let key = key.trim();
        let value = value.trim();
        if key.is_empty() {
            return Err(error(line_no, "key must not be empty".to_string()));
        }

        let section = &mut config.sections[current];
        if section.entries.contains_key(key) {
            let message = if section.name.is_empty() {
                format!("duplicate key `{key}`")
            } else {
                format!("duplicate key `{key}` in section `{}`", section.name)
            };
            return Err(error(line_no, message));
        }
        section.entries.insert(key.to_string(), value.to_string());
    }

    Ok(config)
}
```

I have not compiled or tested this. Where the spec was silent, I made these choices:

- **Lines starting with `[`:** these are always read as section headers, so `[x = 1` or `[a] = b` is an error rather than a key named `[x` or `[a]`.
- **Brackets inside a name:** the name is everything between the first `[` and the final `]`, so `[a]b]` gives a section called `a]b`.
- **Empty sections:** a named section with no keys still appears in `sections()`; only `""` is hidden when empty.
- **Byte order mark:** a leading UTF-8 BOM is skipped rather than reported as an error.
- **Derives on `Config`:** I added `Debug` and `Clone`, since `parse(..).unwrap_err()` in tests needs `Config: Debug`.