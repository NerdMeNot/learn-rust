```rust
//! Text truncation for previews (titles, notification bodies, etc.).

const ELLIPSIS: char = '…';

/// Shortens `text` to at most `max_chars` characters (Unicode scalar values).
///
/// - If `text` has at most `max_chars` characters, it is returned unchanged.
/// - Otherwise the result is as many whole words from the start as fit in
///   `max_chars - 1` characters, with trailing whitespace removed, followed
///   by `…` (U+2026, counted as one character).
/// - If not even the first word fits, the text is cut after `max_chars - 1`
///   characters and `…` is appended.
/// - `max_chars == 0` yields an empty string.
///
/// Words are separated by whitespace as defined by [`char::is_whitespace`].
///
/// Note: lengths are counted in `char`s, so a cut inside a word may split a
/// multi-codepoint grapheme cluster (e.g. an emoji with modifiers).
///
/// ```
/// # use truncate::truncate;
/// assert_eq!(truncate("the quick brown fox", 12), "the quick…");
/// ```
pub fn truncate(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }

    // Byte index of the char at position `max_chars`, if there is one.
    // If there isn't, the text already fits.
    if text.char_indices().nth(max_chars).is_none() {
        return text.to_owned();
    }

    // Room left for content once the ellipsis is accounted for.
    let budget = max_chars - 1;

    // Find the byte index just past the last whole word whose prefix
    // `text[..end]` has at most `budget` characters. A word ends where a
    // whitespace char follows a non-whitespace char. (A word ending at the
    // end of the text can't fit, since the text is longer than `max_chars`.)
    let mut end = 0usize;
    let mut in_word = false;
    for (n, (byte, c)) in text.char_indices().enumerate() {
        if n > budget {
            break;
        }
        if c.is_whitespace() {
            if in_word {
                // `text[..byte]` contains exactly `n` chars, and n <= budget.
                end = byte;
            }
            in_word = false;
        } else {
            in_word = true;
        }
    }

    let kept = if end > 0 {
        &text[..end]
    } else {
        // Not even the first word fits: hard cut after `budget` characters.
        // The text has more than `max_chars` chars, so this index exists.
        let cut = text
            .char_indices()
            .nth(budget)
            .map(|(b, _)| b)
            .unwrap_or(text.len());
        &text[..cut]
    };

    let kept = kept.trim_end();
    let mut out = String::with_capacity(kept.len() + ELLIPSIS.len_utf8());
    out.push_str(kept);
    out.push(ELLIPSIS);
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
        assert_eq!(truncate("hi", 5), "hi");
        assert_eq!(truncate("hello world", 11), "hello world");
        // Trailing whitespace is preserved when no truncation happens.
        assert_eq!(truncate("hi  ", 4), "hi  ");
    }

    #[test]
    fn max_one_is_just_ellipsis() {
        assert_eq!(truncate("hello", 1), "…");
        assert_eq!(truncate("a b", 1), "…");
    }

    #[test]
    fn single_char_fits_at_max_one() {
        assert_eq!(truncate("a", 1), "a");
    }

    #[test]
    fn first_word_too_long_is_cut() {
        assert_eq!(truncate("abcdefghij", 5), "abcd…");
        assert_eq!(truncate("abcdefghij klm", 5), "abcd…");
    }

    #[test]
    fn word_exactly_fills_budget() {
        // budget = 5, "hello" is exactly 5 chars.
        assert_eq!(truncate("hello world", 6), "hello…");
    }

    #[test]
    fn word_one_past_budget_is_dropped() {
        // budget = 7: "hello" fits, "hello wo" doesn't end on a word.
        assert_eq!(truncate("hello world", 8), "hello…");
    }

    #[test]
    fn counts_chars_not_bytes() {
        assert_eq!(truncate("héllo wörld", 8), "héllo…");
        assert_eq!(truncate("日本語のテキスト です", 5), "日本語の…");
        assert_eq!(truncate("🦀🦀🦀 🦀🦀", 5), "🦀🦀🦀…");
    }

    #[test]
    fn trailing_whitespace_before_ellipsis_removed() {
        assert_eq!(truncate("one   two three", 9), "one…");
        assert_eq!(truncate("one\t\ntwo three", 8), "one…");
    }

    #[test]
    fn internal_whitespace_kept() {
        assert_eq!(truncate("a  b c d", 6), "a  b…");
    }

    #[test]
    fn unicode_whitespace_separates_words() {
        // U+3000 IDEOGRAPHIC SPACE and U+00A0 NO-BREAK SPACE are whitespace.
        assert_eq!(truncate("abc\u{3000}def ghi", 8), "abc\u{3000}def…");
        assert_eq!(truncate("abc\u{00A0}defghi", 6), "abc…");
    }

    #[test]
    fn leading_whitespace() {
        assert_eq!(truncate("  ab cd ef", 6), "  ab…");
        // No whole word fits; the hard cut is all whitespace.
        assert_eq!(truncate("   abcdefgh", 3), "…");
    }

    #[test]
    fn never_exceeds_max_chars() {
        let samples = [
            "",
            "a",
            "the quick brown fox jumps over the lazy dog",
            "  leading and trailing  ",
            "supercalifragilisticexpialidocious",
            "héllo wörld ünïcödé tëxt",
            "🦀 🦀🦀 🦀🦀🦀 🦀🦀🦀🦀",
            "a\u{3000}b\u{00A0}c\td\ne",
        ];
        for s in samples {
            for max in 0..=chars(s) + 2 {
                let out = truncate(s, max);
                assert!(
                    chars(&out) <= max,
                    "truncate({s:?}, {max}) = {out:?} is too long"
                );
                if chars(s) <= max {
                    assert_eq!(out, s);
                } else if max > 0 {
                    assert!(out.ends_with('…'));
                    let body = out.strip_suffix('…').unwrap();
                    assert!(s.starts_with(body));
                    assert_eq!(body, body.trim_end());
                }
            }
        }
    }
}
```

A few notes on edge cases:

- **Leading whitespace** is preserved as part of the prefix (e.g. `"  ab cd ef"` → `"  ab…"`). In the hard-cut fallback, trailing whitespace is also trimmed, so `"   abcdefgh"` at 3 gives just `"…"` rather than `"  …"`.
- **Internal runs of whitespace** between kept words stay as they are; only whitespace right before the `…` is removed.
- **Grapheme clusters**: because counting is by `char` as specified, a hard cut can split a multi-codepoint cluster (e.g. a family emoji or a letter with a combining accent). Fixing that would require Unicode segmentation, which std doesn't provide.
- The doctest assumes the crate is named `truncate`; adjust the `use` line if your crate name differs.