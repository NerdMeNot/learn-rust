Can you write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates) that summarises an activity log? Each line is a user name and then an action, like `alice opened report.pdf`.

API:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub user: &'a str,
    pub action: &'a str,
}

pub fn parse(log: &str) -> Vec<Entry<'_>>;

pub fn group_by_user<'a>(entries: &[Entry<'a>]) -> Vec<(&'a str, Vec<&'a str>)>;

pub fn most_active<'a>(entries: &[Entry<'a>]) -> Option<&'a str>;
```

Reply with the complete file in a single ```rust code block.
