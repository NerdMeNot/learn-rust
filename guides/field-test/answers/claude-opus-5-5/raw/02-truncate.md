```rust
//! Text truncation for previews (titles, notification bodies).

/// Shortens `text` to at most `max_chars` characters (Unicode scalar values).
///
/// - If `text` has at most `max_chars` characters, it is returned unchanged.
/// - Otherwise the result keeps as many whole words from the start as fit in
///   `max_chars - 1` characters, with trailing whitespace removed, followed by
///   `…` (U+2026, counted as one character).
/// - If not even the first word fits, the text is cut after `max_chars - 1`
///   characters and `…` is appended.
/// - `max_chars == 0` yields an empty string.
///
/// Words are separated by whitespace as defined by [`char::is_whitespace`].
///
/// ```
/// # use truncate::truncate;
/// assert_eq!(truncate("the quick brown fox", 12), "the quick…");
/// ```
pub fn truncate(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }

    // Fits as-is: there is no character at index `max_chars`.
    if text.chars().nth(max_chars).is_none() {
        return text.to_string();
    }

    // Room left for content once the ellipsis is accounted for.
    let budget = max_chars - 1;

    // Byte offset of the first character that does not fit. It exists because
    // the text has more than `max_chars` (> `budget`) characters.
    let cut = text
        .char_indices()
        .nth(budget)
        .map(|(i, _)| i)
        .expect("text has more than max_chars characters");

    let prefix = &text[..cut];
    let next = text[cut..]
        .chars()
        .next()
        .expect("text has more than max_chars characters");

    // If the next character is whitespace, the prefix ends on a word boundary
    // and every word in it is whole. Otherwise the last word in the prefix is
    // partial, so drop everything from the last whitespace onwards.
    let whole_words = if next.is_whitespace() {
        prefix
    } else {
        match prefix.rfind(char::is_whitespace) {
            Some(i) => &prefix[..i],
            None => "",
        }
    };

    let kept = whole_words.trim_end();
    let kept = if kept.is_empty() {
        // Not even the first word fits: hard cut after `budget` characters.
        prefix.trim_end()
    } else {
        kept
    };

    let mut out = String::with_capacity(kept.len() + '…'.len_utf8());
    out.push_str(kept);
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::truncate;

    fn chars(s: &str) -> usize {
        s.chars().count()
    }

    #[test]
    fn example_from_spec() {
        assert_eq!(truncate("the quick brown fox", 12), "the quick…");
    }

    #[test]
    fn zero_gives_empty() {
        assert_eq!(truncate("hello", 0), "");
        assert_eq!(truncate("", 0), "");
    }

    #[test]
    fn short_text_unchanged() {
        assert_eq!(truncate("", 5), "");
        assert_eq!(truncate("hello", 5), "hello");
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("  padded  ", 10), "  padded  ");
    }

    #[test]
    fn counts_chars_not_bytes() {
        // 5 chars, many more bytes.
        assert_eq!(truncate("héllo", 5), "héllo");
        assert_eq!(truncate("日本語のテキスト", 8), "日本語のテキスト");
        assert_eq!(truncate("日本語のテキスト", 5), "日本語の…");
    }

    #[test]
    fn boundary_exactly_at_cut() {
        // budget = 9 -> "the quick", next char is ' '.
        assert_eq!(truncate("the quick brown", 10), "the quick…");
    }

    #[test]
    fn trailing_whitespace_removed() {
        // budget = 11 -> "the quick  " (two spaces), next is 'b'.
        assert_eq!(truncate("the quick   brown fox", 12), "the quick…");
        // Next char is whitespace, prefix ends with spaces.
        assert_eq!(truncate("one  \t  two three", 7), "one…");
    }

    #[test]
    fn first_word_too_long_is_cut() {
        assert_eq!(truncate("supercalifragilistic", 6), "super…");
        assert_eq!(truncate("supercalifragilistic word", 6), "super…");
        assert_eq!(truncate("ünïcödéwörd", 4), "ünï…");
    }

    #[test]
    fn max_one_is_just_ellipsis() {
        assert_eq!(truncate("hello", 1), "…");
        assert_eq!(truncate("a b", 1), "…");
        assert_eq!(truncate("a", 1), "a");
    }

    #[test]
    fn unicode_whitespace_separates_words() {
        // U+3000 IDEOGRAPHIC SPACE and U+00A0 NO-BREAK SPACE are whitespace.
        assert_eq!(truncate("foo\u{3000}barbaz", 6), "foo…");
        assert_eq!(truncate("foo\u{a0}barbaz", 6), "foo…");
    }

    #[test]
    fn result_never_exceeds_max() {
        let samples = [
            "the quick brown fox jumps over the lazy dog",
            "日本語 の テキスト です",
            "   leading spaces here",
            "nospacesatallinthisstring",
            "emoji 🎉🎉🎉 party 🥳 time",
        ];
        for s in samples {
            for max in 0..=chars(s) + 2 {
                let out = truncate(s, max);
                assert!(chars(&out) <= max, "{s:?} @ {max} -> {out:?}");
                if chars(s) <= max {
                    assert_eq!(out, s);
                } else if max > 0 {
                    assert!(out.ends_with('…'));
                }
            }
        }
    }
}
```