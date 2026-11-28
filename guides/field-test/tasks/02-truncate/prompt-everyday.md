Can you write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates) with a function that shortens text for previews: it should fit in `max_chars`, `…` included, breaking between words when it can.

```rust
pub fn truncate(text: &str, max_chars: usize) -> String;
```

Reply with the complete file in a single ```rust code block.
