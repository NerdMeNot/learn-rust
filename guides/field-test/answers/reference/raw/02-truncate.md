```rust
//! Shortening text for previews, counting characters rather than bytes.

/// Shortens `text` to at most `max_chars` characters, cutting at a word boundary when
/// it can and ending with `…`.
pub fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let Some(budget) = max_chars.checked_sub(1) else {
        return String::new();
    };
    // The byte offset just after the first `budget` characters. The text is longer than
    // `max_chars`, so there is always a character there.
    let end = text
        .char_indices()
        .nth(budget)
        .map_or(text.len(), |(i, _)| i);
    let (head, rest) = text.split_at(end);
    let at_word_end = rest.starts_with(char::is_whitespace);
    let words = if at_word_end {
        head
    } else {
        head.rfind(char::is_whitespace).map_or("", |i| &head[..i])
    };
    let words = words.trim_end();
    // No whole word fits: cut the first one.
    let kept = if words.is_empty() { head } else { words };
    format!("{kept}…")
}
```
