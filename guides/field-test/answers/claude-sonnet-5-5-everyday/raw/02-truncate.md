```rust
//! Text truncation for previews.

/// Shortens `text` so the result is at most `max_chars` characters long,
/// including the trailing `…`.
///
/// - If `text` already fits, it is returned unchanged.
/// - Otherwise the text is cut at the last word boundary that leaves room
///   for the `…`, and trailing whitespace before the `…` is removed.
/// - If there is no word boundary to break at (one long word), the text is
///   cut mid-word.
/// - If `max_chars` is 0, the result is empty.
///
/// "Characters" are Unicode scalar values (`char`s), not grapheme clusters,
/// so a combining sequence or multi-codepoint emoji can be split.
pub fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }

    // Leave one char of room for the ellipsis.
    let budget = max_chars - 1;

    // Byte offset just past the first `budget` chars. `text` has more than
    // `max_chars` chars, so the `budget`-th char always exists.
    let cut = text
        .char_indices()
        .nth(budget)
        .map_or(text.len(), |(i, _)| i);
    let head = &text[..cut];

    // If the cut lands right before whitespace, it is already between words.
    // Otherwise back up to the last whitespace inside `head`.
    let next_is_space = text[cut..].chars().next().is_some_and(char::is_whitespace);
    let at_word_boundary = if next_is_space {
        head
    } else {
        match head.rfind(char::is_whitespace) {
            Some(i) => &head[..i],
            None => head,
        }
    };

    let mut kept = at_word_boundary.trim_end();
    if kept.is_empty() {
        // The only whitespace was leading; fall back to a hard cut.
        kept = head.trim_end();
    }

    let mut out = String::with_capacity(kept.len() + '…'.len_utf8());
    out.push_str(kept);
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::truncate;

    fn len(s: &str) -> usize {
        s.chars().count()
    }

    #[test]
    fn fits_unchanged() {
        assert_eq!(truncate("hello world", 11), "hello world");
        assert_eq!(truncate("hello world", 50), "hello world");
        assert_eq!(truncate("", 0), "");
    }

    #[test]
    fn breaks_between_words() {
        assert_eq!(truncate("hello world", 10), "hello…");
        assert_eq!(truncate("hello world", 6), "hello…");
        assert_eq!(truncate("the quick brown fox", 12), "the quick…");
    }

    #[test]
    fn collapses_whitespace_before_ellipsis() {
        assert_eq!(truncate("hello   world", 9), "hello…");
    }

    #[test]
    fn hard_cut_for_single_long_word() {
        assert_eq!(truncate("hello world", 5), "hell…");
        assert_eq!(truncate("abcdefghij", 4), "abc…");
    }

    #[test]
    fn leading_whitespace_falls_back_to_hard_cut() {
        assert_eq!(truncate("   abcdefghij", 7), "   abc…".trim_end_matches(' '));
        assert!(len(&truncate("   abcdefghij", 7)) <= 7);
    }

    #[test]
    fn tiny_limits() {
        assert_eq!(truncate("abc", 0), "");
        assert_eq!(truncate("abc", 1), "…");
        assert_eq!(truncate("a b", 2), "a…");
    }

    #[test]
    fn multibyte_safe() {
        assert_eq!(truncate("héllo wörld", 8), "héllo…");
        assert_eq!(truncate("日本語のテキスト", 4), "日本語…");
    }

    #[test]
    fn never_exceeds_limit() {
        let text = "Lorem ipsum dolor sit amet, consectetur adipiscing elit.";
        for max in 0..=len(text) + 2 {
            let out = truncate(text, max);
            assert!(len(&out) <= max, "max={max} out={out:?}");
        }
    }
}
```