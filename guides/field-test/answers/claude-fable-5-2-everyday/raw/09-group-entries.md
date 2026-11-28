```rust
//! Summarise an activity log.
//!
//! Each line of the log is a user name followed by an action, separated by
//! whitespace, e.g. `alice opened report.pdf`.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub user: &'a str,
    pub action: &'a str,
}

/// Parses a log into entries, in the order they appear.
///
/// The user is the first whitespace-delimited token on a line; the action is
/// the rest of the line with surrounding whitespace trimmed. Blank lines and
/// lines without an action (a user name on its own) are skipped.
pub fn parse(log: &str) -> Vec<Entry<'_>> {
    log.lines()
        .filter_map(|line| {
            let (user, rest) = line.trim().split_once(char::is_whitespace)?;
            Some(Entry {
                user,
                action: rest.trim_start(),
            })
        })
        .collect()
}

/// Groups actions by user.
///
/// Users appear in order of their first entry, and each user's actions are
/// kept in their original order.
pub fn group_by_user<'a>(entries: &[Entry<'a>]) -> Vec<(&'a str, Vec<&'a str>)> {
    let mut index: HashMap<&'a str, usize> = HashMap::new();
    let mut groups: Vec<(&'a str, Vec<&'a str>)> = Vec::new();

    for entry in entries {
        let i = *index.entry(entry.user).or_insert_with(|| {
            groups.push((entry.user, Vec::new()));
            groups.len() - 1
        });
        groups[i].1.push(entry.action);
    }

    groups
}

/// Returns the user with the most entries, or `None` if there are no entries.
///
/// Ties are broken in favour of the user who appears first in the log.
pub fn most_active<'a>(entries: &[Entry<'a>]) -> Option<&'a str> {
    let mut index: HashMap<&'a str, usize> = HashMap::new();
    let mut counts: Vec<(&'a str, usize)> = Vec::new();

    for entry in entries {
        let i = *index.entry(entry.user).or_insert_with(|| {
            counts.push((entry.user, 0));
            counts.len() - 1
        });
        counts[i].1 += 1;
    }

    let mut best: Option<(&'a str, usize)> = None;
    for &(user, count) in &counts {
        if best.is_none_or(|(_, best_count)| count > best_count) {
            best = Some((user, count));
        }
    }
    best.map(|(user, _)| user)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
alice opened report.pdf
bob   deleted notes.txt

  alice closed report.pdf  \r
carol
bob logged out
alice logged out
";

    #[test]
    fn parses_lines() {
        let entries = parse(LOG);
        assert_eq!(entries.len(), 5);
        assert_eq!(
            entries[0],
            Entry { user: "alice", action: "opened report.pdf" }
        );
        assert_eq!(
            entries[1],
            Entry { user: "bob", action: "deleted notes.txt" }
        );
        assert_eq!(
            entries[2],
            Entry { user: "alice", action: "closed report.pdf" }
        );
    }

    #[test]
    fn skips_blank_and_actionless_lines() {
        assert!(parse("").is_empty());
        assert!(parse("\n   \n\t\n").is_empty());
        assert!(parse("carol\n").is_empty());
    }

    #[test]
    fn groups_in_first_seen_order() {
        let entries = parse(LOG);
        assert_eq!(
            group_by_user(&entries),
            vec![
                (
                    "alice",
                    vec!["opened report.pdf", "closed report.pdf", "logged out"]
                ),
                ("bob", vec!["deleted notes.txt", "logged out"]),
            ]
        );
    }

    #[test]
    fn finds_most_active() {
        assert_eq!(most_active(&parse(LOG)), Some("alice"));
        assert_eq!(most_active(&[]), None);
    }

    #[test]
    fn most_active_tie_goes_to_first_seen() {
        let entries = parse("bob a\nalice b\nalice c\nbob d\n");
        assert_eq!(most_active(&entries), Some("bob"));
    }
}
```

I have not compiled or run this, so the included tests are untested. The spec left a few behaviours open, and I chose these:

- **Lines without an action:** a line with only a user name (and any blank line) is skipped rather than recorded with an empty action.
- **Group order:** users appear in order of their first entry, with each user's actions in log order.
- **Ties in `most_active`:** the user who appears first in the log wins.