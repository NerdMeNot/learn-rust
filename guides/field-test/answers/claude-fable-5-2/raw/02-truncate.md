```rust
//! Text truncation for previews (titles, notification bodies).

/// Shortens `text` to at most `max_chars` characters (`char`s, not bytes).
///
/// - If `text` has at most `max_chars` characters, it is returned unchanged.
/// - Otherwise the result ends in `…` (U+2026, counted as one character) and
///   holds as many whole words from the start as fit in `max_chars - 1`
///   characters, with trailing whitespace removed.
/// - If not even the first word fits, it is cut after `max_chars - 1`
///   characters and `…` is appended.
/// - `max_chars == 0` yields an empty string.
///
/// Words are separated by whitespace as defined by `char::is_whitespace`.
pub fn truncate(text: &str, max_chars: usize) -> String {
    const ELLIPSIS: char = '…';

    if max_chars == 0 {
        return String::new();
    }

    // Locate the character at index `max_chars - 1`: the first character that
    // will not be kept if we have to truncate. `cut` is its byte offset.
    let mut indices = text.char_indices();
    let Some((cut, next)) = indices.nth(max_chars - 1) else {
        // Fewer than `max_chars` characters.
        return text.to_string();
    };
    if indices.next().is_none() {
        // Exactly `max_chars` characters.
        return text.to_string();
    }

    // The first `max_chars - 1` characters; always on a char boundary.
    let prefix = &text[..cut];

    let kept = if next.is_whitespace() {
        // The prefix ends exactly at a word boundary.
        prefix.trim_end()
    } else {
        // The prefix ends in the middle of a word: drop that partial word.
        let whole_words = match prefix.rfind(char::is_whitespace) {
            Some(i) => prefix[..i].trim_end(),
            None => "",
        };
        if whole_words.is_empty() {
            // Not even the first word fits: hard cut.
            prefix.trim_end()
        } else {
            whole_words
        }
    };

    let mut out = String::with_capacity(kept.len() + ELLIPSIS.len_utf8());
    out.push_str(kept);
    out.push(ELLIPSIS);
    out
}

#[cfg(test)]
mod tests {
    use super::truncate;

    #[test]
    fn example() {
        assert_eq!(truncate("the quick brown fox", 12), "the quick…");
    }

    #[test]
    fn fits_unchanged() {
        assert_eq!(truncate("hello", 5), "hello");
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("", 3), "");
        assert_eq!(truncate("  hi  ", 6), "  hi  ");
    }

    #[test]
    fn zero_max() {
        assert_eq!(truncate("hello", 0), "");
        assert_eq!(truncate("", 0), "");
    }

    #[test]
    fn word_boundaries() {
        assert_eq!(truncate("the quick brown fox", 10), "the quick…");
        assert_eq!(truncate("the quick brown fox", 9), "the…");
        assert_eq!(truncate("the   quick brown", 8), "the…");
        assert_eq!(truncate("the quick brown fox", 4), "the…");
    }

    #[test]
    fn first_word_too_long() {
        assert_eq!(truncate("extraordinary", 5), "extr…");
        assert_eq!(truncate("hello world", 1), "…");
        assert_eq!(truncate("hello world", 3), "he…");
    }

    #[test]
    fn unicode() {
        assert_eq!(truncate("héllo wörld ünïcode", 12), "héllo wörld…");
        assert_eq!(truncate("日本語のテキスト", 4), "日本語…");
        assert_eq!(truncate("привет\u{3000}мир друзья", 11), "привет\u{3000}мир…");
    }

    #[test]
    fn whitespace_edge_cases() {
        assert_eq!(truncate("  hello world", 8), "  hello…");
        assert_eq!(truncate("  hello world", 6), "  hel…");
        assert_eq!(truncate("       ", 3), "…");
    }
}
```

Two cases the rules leave open, and how I handled them:

- **Leading whitespace is kept**, and counts toward the limit: `truncate("  hello world", 8)` is `"  hello…"`.
- **Whitespace-only cuts collapse to `…`**: if the kept part would be nothing but whitespace, as in `truncate("       ", 3)`, the result is just `"…"`.

I have not compiled this or run the tests here; `cargo test` will exercise the included test module.