```rust
//! Text truncation for previews.

const ELLIPSIS: char = '…';

/// Shortens `text` so that it is at most `max_chars` characters long,
/// including the trailing `…` that is appended when anything is cut off.
///
/// * Text that already fits is returned unchanged.
/// * The cut is made between words when possible, and whitespace before the
///   ellipsis is removed. If the first word alone is too long, it is cut
///   mid-word.
/// * Lengths are measured in Unicode scalar values (`char`s), not bytes, so
///   the result is always valid UTF-8 and never splits a code point.
/// * `max_chars == 0` yields an empty string.
///
/// ```
/// use preview::truncate;
///
/// assert_eq!(truncate("The quick brown fox", 12), "The quick…");
/// assert_eq!(truncate("short", 10), "short");
/// ```
pub fn truncate(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if char_offset(text, max_chars).is_none() {
        return text.to_owned();
    }

    // Only trailing whitespace overflows: dropping it loses nothing visible,
    // so no ellipsis is needed.
    let text = text.trim_end();
    if char_offset(text, max_chars).is_none() {
        return text.to_owned();
    }

    // Reserve one character for the ellipsis. `text` has more than
    // `max_chars` characters, so this offset always exists.
    let cut = char_offset(text, max_chars - 1).unwrap_or(text.len());
    let head = &text[..cut];
    let cut_is_between_words = text[cut..].chars().next().is_some_and(char::is_whitespace);

    let kept = if cut_is_between_words {
        head.trim_end()
    } else {
        match head.rfind(char::is_whitespace) {
            Some(space) => {
                let at_word_boundary = head[..space].trim_end();
                if at_word_boundary.is_empty() {
                    // Nothing but leading whitespace before the long word:
                    // cut it mid-word.
                    head
                } else {
                    at_word_boundary
                }
            }
            // A single word longer than the budget: cut it mid-word.
            None => head,
        }
    };

    let mut out = String::with_capacity(kept.len() + ELLIPSIS.len_utf8());
    out.push_str(kept);
    out.push(ELLIPSIS);
    out
}

/// Byte offset of the `n`-th character (0-based), or `None` if `text` has
/// `n` characters or fewer.
fn char_offset(text: &str, n: usize) -> Option<usize> {
    text.char_indices().nth(n).map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_unchanged() {
        assert_eq!(truncate("", 5), "");
        assert_eq!(truncate("hello", 5), "hello");
        assert_eq!(truncate("hello world", 100), "hello world");
    }

    #[test]
    fn zero_and_one() {
        assert_eq!(truncate("hello", 0), "");
        assert_eq!(truncate("", 0), "");
        assert_eq!(truncate("hello", 1), "…");
        assert_eq!(truncate("h", 1), "h");
    }

    #[test]
    fn breaks_between_words() {
        assert_eq!(truncate("The quick brown fox", 12), "The quick…");
        assert_eq!(truncate("The quick brown fox", 11), "The quick…");
        assert_eq!(truncate("The quick brown fox", 10), "The quick…");
        assert_eq!(truncate("The quick brown fox", 9), "The…");
    }

    #[test]
    fn long_word_is_cut_mid_word() {
        assert_eq!(truncate("supercalifragilistic", 6), "super…");
        assert_eq!(truncate("  supercalifragilistic", 6), "  sup…");
    }

    #[test]
    fn whitespace_handling() {
        assert_eq!(truncate("hello   world", 8), "hello…");
        assert_eq!(truncate("hello\n\tworld again", 9), "hello…");
        assert_eq!(truncate("hello   ", 5), "hello");
    }

    #[test]
    fn counts_chars_not_bytes() {
        assert_eq!(truncate("héllo wörld", 11), "héllo wörld");
        assert_eq!(truncate("héllo wörld again", 12), "héllo wörld…");
        assert_eq!(truncate("日本語のテキスト", 4), "日本語…");
    }

    #[test]
    fn never_exceeds_limit() {
        let text = "a bb  ccc\tdddd eeeee ffffff";
        for max in 0..40 {
            assert!(truncate(text, max).chars().count() <= max);
        }
    }
}
```

I have not compiled or run this, so the tests are untested. The doctest imports the crate as `preview`; change that line to match the package name in your `Cargo.toml`.

- **Length unit:** `max_chars` counts Unicode `char`s, so a multi-code-point emoji or a letter with a combining accent counts as several and could be split. Fixing that needs grapheme segmentation, which is outside std.
- **Trailing whitespace:** if the text only overflows because of trailing whitespace, it is trimmed and returned without an ellipsis.