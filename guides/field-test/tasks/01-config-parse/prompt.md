I need a small parser for an INI-style config format in Rust. Please write `src/lib.rs` for a library crate (edition 2024, std only, no external crates).

The format:

- `[section]` starts a section. The name is trimmed and must not be empty. A section can appear more than once; its keys then go into the same section.
- `key = value` sets a key in the current section. Split on the first `=`; trim the key and the value. The key must not be empty; the value may be empty.
- Keys before the first section header belong to the section `""`.
- Blank lines, and lines whose first non-space character is `#` or `;`, are ignored.
- Setting the same key twice in the same section is an error.
- Any other line is an error.

Errors should say which line (counting from 1) is wrong. Bad input should give an error, not a panic.

The public API should be exactly:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}
// ParseError implements std::fmt::Display (mentioning the line number) and std::error::Error.

pub struct Config { /* up to you */ }

impl Config {
    /// The value of `key` in `section`, if it is set.
    pub fn get(&self, section: &str, key: &str) -> Option<&str>;
    /// Section names in the order they first appear. Includes "" only if it has keys.
    pub fn sections(&self) -> Vec<&str>;
}

pub fn parse(input: &str) -> Result<Config, ParseError>;
```

Reply with the complete file in a single ```rust code block.
