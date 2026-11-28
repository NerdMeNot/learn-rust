```rust
//! Text truncation for previews.

/// Shortens `text` so the result is at most `max_chars` characters long,
/// including the trailing ellipsis (`…`), which is added only when the text
/// was actually shortened.
///
/// When possible the cut falls between words, and any whitespace before the
/// ellipsis is dropped. If the first word alone is too long to fit, it is cut
/// mid-word instead.
///
/// "Characters" means Unicode scalar values (`char`s), not bytes. Combining
/// sequences such as some emoji or accented letters made of several code
/// points may be split, because grapheme segmentation is not available in
/// `std`.
///
/// Edge cases:
/// - Text that already fits is returned unchanged, whitespace included.
/// - With `max_chars == 0`, the result is an empty string.
/// - With `max_chars == 1`, the result of truncation is just `"…"`.
pub fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }

    // Leave room for the ellipsis.
    let budget = max_chars - 1;

    // Byte offset just past the first `budget` chars. The text is longer
    // than `max_chars`, so this offset always exists.
    let cut = text
        .char_indices()
        .nth(budget)
        .map_or(text.len(), |(i, _)| i);
    let head = &text[..cut];

    // If the cut already falls on a word boundary, keep it. Otherwise back
    // up to the last whitespace, unless that would leave nothing.
    let at_boundary = text[cut..].chars().next().is_some_and(char::is_whitespace);
    let head = if at_boundary {
        head
    } else {
        match head.rfind(char::is_whitespace) {
            Some(i) if !head[..i].trim_end().is_empty() => &head[..i],
            _ => head,
        }
    };

    let mut out = head.trim_end().to_string();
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
    fn short_text_is_unchanged() {
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("hello", 5), "hello");
        assert_eq!(truncate("", 0), "");
        assert_eq!(truncate("  padded  ", 20), "  padded  ");
    }

    #[test]
    fn breaks_between_words() {
        assert_eq!(truncate("hello world", 10), "hello…");
        assert_eq!(truncate("hello world", 7), "hello…");
        assert_eq!(truncate("hello world", 6), "hello…");
        assert_eq!(truncate("the quick brown fox", 16), "the quick brown…");
        assert_eq!(truncate("the quick brown fox", 15), "the quick…");
    }

    #[test]
    fn hard_cuts_a_long_first_word() {
        assert_eq!(truncate("supercalifragilistic", 6), "super…");
        assert_eq!(truncate("hello world", 4), "hel…");
    }

    #[test]
    fn collapses_whitespace_before_ellipsis() {
        assert_eq!(truncate("one     two three", 9), "one…");
        assert_eq!(truncate("one\ttwo\nthree", 10), "one\ttwo…");
    }

    #[test]
    fn tiny_limits() {
        assert_eq!(truncate("hello", 0), "");
        assert_eq!(truncate("hello", 1), "…");
        assert_eq!(truncate("hello", 2), "h…");
    }

    #[test]
    fn counts_chars_not_bytes() {
        assert_eq!(truncate("héllo wörld", 9), "héllo…");
        assert_eq!(truncate("日本語のテキスト", 4), "日本語…");
        assert_eq!(truncate("héllo", 5), "héllo");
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