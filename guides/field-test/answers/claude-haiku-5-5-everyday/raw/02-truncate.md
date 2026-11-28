```rust
//! Text preview helpers.

/// The ellipsis appended to truncated text. It counts as one character.
const ELLIPSIS: char = '…';

/// Shortens `text` for previews so the result has at most `max_chars`
/// characters, counting the trailing `…` when truncation happens.
///
/// Lengths are counted in Unicode scalar values (`char`s), not bytes.
/// When possible the cut falls at a whitespace boundary so that words
/// stay intact. If no whitespace is available, the text is cut mid-word.
///
/// * If `text` already fits, it is returned unchanged.
/// * If `max_chars == 0`, an empty string is returned.
/// * If `max_chars == 1` and truncation is needed, only `…` is returned.
pub fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }

    // Reserve one character for the ellipsis.
    let budget = max_chars - 1;

    // Byte offset of the first character that does not fit in the budget.
    // The text is longer than `max_chars`, so this char exists.
    let end = text
        .char_indices()
        .nth(budget)
        .map(|(i, _)| i)
        .unwrap_or(text.len());

    // If the character right after the kept prefix is whitespace, the cut
    // already falls on a word boundary. Otherwise, back up to the last
    // whitespace inside the prefix, if there is one.
    let next_is_space = text[end..].chars().next().is_some_and(char::is_whitespace);
    let cut = if next_is_space {
        end
    } else {
        text[..end]
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_whitespace())
            .map(|(i, _)| i)
            .unwrap_or(end)
    };

    let mut out = text[..cut].trim_end().to_string();
    out.push(ELLIPSIS);
    out
}

#[cfg(test)]
mod tests {
    use super::truncate;

    #[test]
    fn short_text_is_unchanged() {
        assert_eq!(truncate("hi", 5), "hi");
        assert_eq!(truncate("hello", 5), "hello");
    }

    #[test]
    fn breaks_at_word_boundary() {
        assert_eq!(truncate("hello world", 8), "hello…");
    }

    #[test]
    fn cuts_when_next_char_is_space() {
        assert_eq!(truncate("hello world", 6), "hello…");
    }

    #[test]
    fn hard_cut_without_whitespace() {
        assert_eq!(truncate("abcdefgh", 4), "abc…");
    }

    #[test]
    fn counts_chars_not_bytes() {
        assert_eq!(truncate("héllo wörld", 7), "héllo…");
    }

    #[test]
    fn edge_lengths() {
        assert_eq!(truncate("hello", 0), "");
        assert_eq!(truncate("hello", 1), "…");
    }

    #[test]
    fn result_never_exceeds_max_chars() {
        let text = "the quick brown fox jumps over the lazy dog";
        for max in 0..=text.chars().count() + 2 {
            let out = truncate(text, max);
            assert!(out.chars().count() <= max, "max={max} out={out:?}");
        }
    }
}
```