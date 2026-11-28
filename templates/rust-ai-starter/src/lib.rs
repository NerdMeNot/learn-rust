//! The library: replace this with your own code.
//!
//! It parses `key=value` settings, in the shape the lints in `Cargo.toml` ask for:
//! a function that can fail returns a `Result` with its own error type, not a panic.

use std::fmt;

/// One `key=value` setting.
#[derive(Debug, PartialEq, Eq)]
pub struct Setting {
    pub key: String,
    pub value: String,
}

/// What can go wrong when parsing a setting.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// The line has no `=`.
    MissingEquals(String),
    /// Nothing comes before the `=`.
    EmptyKey(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MissingEquals(line) => write!(f, "no `=` in {line:?}"),
            ParseError::EmptyKey(line) => write!(f, "no key before `=` in {line:?}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a line like `port=8080`. Spaces around the key and the value are trimmed.
///
/// ```
/// let setting = rust_ai_starter::parse_setting("port = 8080")?;
/// assert_eq!(setting.key, "port");
/// assert_eq!(setting.value, "8080");
/// # Ok::<(), rust_ai_starter::ParseError>(())
/// ```
pub fn parse_setting(line: &str) -> Result<Setting, ParseError> {
    let (key, value) = line
        .split_once('=')
        .ok_or_else(|| ParseError::MissingEquals(line.to_string()))?;
    let key = key.trim();
    if key.is_empty() {
        return Err(ParseError::EmptyKey(line.to_string()));
    }
    Ok(Setting {
        key: key.to_string(),
        value: value.trim().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_setting() {
        let setting = parse_setting("name=demo").unwrap();
        assert_eq!(setting.key, "name");
        assert_eq!(setting.value, "demo");
    }

    #[test]
    fn missing_equals_is_an_error() {
        let err = parse_setting("name").unwrap_err();
        assert_eq!(err.to_string(), r#"no `=` in "name""#);
    }

    #[test]
    fn empty_key_is_an_error() {
        let err = parse_setting(" =demo").unwrap_err();
        assert_eq!(err, ParseError::EmptyKey(" =demo".to_string()));
    }
}
