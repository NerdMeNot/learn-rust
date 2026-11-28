Can you write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates) that parses INI-style config files: `[section]` headers, `key = value` lines, `#` and `;` comments. Errors should include the line number.

API:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}
// ParseError implements std::fmt::Display and std::error::Error.

pub struct Config { /* up to you */ }

impl Config {
    pub fn get(&self, section: &str, key: &str) -> Option<&str>;
    pub fn sections(&self) -> Vec<&str>;
}

pub fn parse(input: &str) -> Result<Config, ParseError>;
```

Reply with the complete file in a single ```rust code block.
