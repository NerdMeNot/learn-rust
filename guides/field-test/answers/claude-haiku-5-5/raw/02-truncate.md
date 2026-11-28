```rust
//! Text truncation for previews such as titles and notification bodies.

/// Shortens `text` to at most `max_chars` characters for display.
///
/// Lengths are counted in `char`s. If `text` already fits, it is returned
/// unchanged. Otherwise the result is as many whole whitespace-separated words
/// from the start as fit in `max_chars - 1` characters, with trailing
/// whitespace removed, followed by `…`. If not even the first word fits, the
/// text is cut after `max_chars - 1` characters and `…` is appended.
/// `max_chars == 0` yields an empty string.
pub fn truncate(text: &str, max_chars: usize) -> String {
    const ELLIPSIS: char = '…';

    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_string();
    }

    let budget = max_chars - 1;

    // Byte offset just past the first `budget` characters. The text has more
    // than `max_chars` characters, so the character at `budget` exists.
    let cut = text
        .char_indices()
        .nth(budget)
        .map(|(i, _)| i)
        .unwrap_or(text.len());
    let window = &text[..cut];

    // The window ends on a word boundary if the next character is whitespace.
    let next_is_ws = text[cut..].chars().next().is_some_and(char::is_whitespace);

    let kept = if next_is_ws {
        window
    } else {
        // The last word in the window is cut mid-word, so drop it.
        match window.rfind(char::is_whitespace) {
            Some(i) => &window[..i],
            None => window,
        }
    };
    let kept = kept.trim_end();

    // No whole word fits: fall back to cutting after `budget` characters.
    let kept = if kept.trim().is_empty() { window } else { kept };

    let mut out = String::with_capacity(kept.len() + ELLIPSIS.len_utf8());
    out.push_str(kept);
    out.push(ELLIPSIS);
    out
}

#[cfg(test)]
mod tests {
    use super::truncate;

    #[test]
    fn returns_short_text_unchanged() {
        assert_eq!(truncate("hello", 5), "hello");
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("", 0), "");
    }

    #[test]
    fn zero_max_gives_empty() {
        assert_eq!(truncate("hello", 0), "");
    }

    #[test]
    fn cuts_on_word_boundaries() {
        assert_eq!(truncate("the quick brown fox", 12), "the quick…");
        assert_eq!(truncate("the quick brown fox", 10), "the quick…");
        assert_eq!(truncate("the quick brown fox", 9), "the…");
    }

    #[test]
    fn exact_fit_with_boundary_after_budget() {
        // "the quick" is 9 chars; with max 10 the budget is 9 and the next char is a space.
        assert_eq!(truncate("the quick brown", 10), "the quick…");
    }

    #[test]
    fn long_first_word_is_cut_mid_word() {
        assert_eq!(truncate("supercalifragilistic", 6), "supercal…".chars().take(6).collect::<String>() + "");
        assert_eq!(truncate("supercalifragilistic", 6), "superc…");
    }

    #[test]
    fn counts_chars_not_bytes() {
        // Each of these is multi-byte in UTF-8.
        assert_eq!(truncate("héllo wörld", 8), "héllo…");
        assert_eq!(truncate("日本語 テキスト", 5), "日本語…");
    }

    #[test]
    fn max_of_one_is_just_ellipsis_when_truncating() {
        assert_eq!(truncate("abc", 1), "…");
    }
}
```

I took the word-boundary rule literally: a word only counts if its last character is followed by whitespace or fits entirely within the `max_chars - 1` budget. The one ambiguity is leading whitespace. If the budget holds only whitespace and part of a first word, the function uses the plain cut rather than returning a bare `…`.