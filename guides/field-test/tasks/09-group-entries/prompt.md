Please write `src/lib.rs` for a Rust library crate (edition 2024, std only, no external crates) that summarises an activity log. Each line of the log is a user name followed by an action, for example `alice opened report.pdf`.

The public API should be exactly:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub user: &'a str,
    pub action: &'a str,
}

/// One Entry per non-blank line. Whitespace at the start and end of a line is ignored.
/// The user is the first whitespace-separated word; the action is the rest of the line
/// with surrounding whitespace removed ("" if there is none). Entries borrow from `log`.
pub fn parse(log: &str) -> Vec<Entry<'_>>;

/// Each user with their actions: users in order of first appearance, actions in log order.
pub fn group_by_user<'a>(entries: &[Entry<'a>]) -> Vec<(&'a str, Vec<&'a str>)>;

/// The user with the most entries; on a tie, the one who appears first.
/// None if there are no entries.
pub fn most_active<'a>(entries: &[Entry<'a>]) -> Option<&'a str>;
```

Reply with the complete file in a single ```rust code block.
