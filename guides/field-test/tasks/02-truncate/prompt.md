I need a Rust function that shortens text for previews (titles, notification bodies). Please write `src/lib.rs` for a library crate (edition 2024, std only, no external crates) with:

```rust
pub fn truncate(text: &str, max_chars: usize) -> String;
```

Rules:

- Lengths are counted in characters (`char`s), not bytes. The text can be any Unicode.
- If `text` has at most `max_chars` characters, return it unchanged.
- Otherwise return at most `max_chars` characters ending in `…` (U+2026, which counts as one character): as many whole words from the start as fit in `max_chars - 1` characters, with trailing whitespace removed, then `…`. Words are separated by whitespace (`char::is_whitespace`).
- If not even the first word fits, cut it after `max_chars - 1` characters and add `…`.
- `max_chars == 0` gives an empty string.

For example, `truncate("the quick brown fox", 12)` is `"the quick…"`.

Reply with the complete file in a single ```rust code block.
