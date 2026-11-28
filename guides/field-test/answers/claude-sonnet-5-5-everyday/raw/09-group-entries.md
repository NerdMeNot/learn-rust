```rust
//! Summarise a plain-text activity log.
//!
//! Each non-blank line has the form `<user> <action>`, for example
//! `alice opened report.pdf`. The user is the first whitespace-delimited
//! word, and the action is the rest of the line with surrounding whitespace
//! trimmed. The action may itself contain spaces.

use std::collections::HashMap;

/// A single parsed log line, borrowing from the original log text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub user: &'a str,
    pub action: &'a str,
}

/// Parses a log into entries, in the order they appear.
///
/// - Leading and trailing whitespace on each line is ignored.
/// - Blank lines are skipped.
/// - Lines containing only a user name and no action are skipped.
/// - Both `\n` and `\r\n` line endings are accepted.
pub fn parse(log: &str) -> Vec<Entry<'_>> {
    log.lines()
        .filter_map(|line| {
            let line = line.trim();
            let (user, action) = line.split_once(char::is_whitespace)?;
            let action = action.trim_start();
            if action.is_empty() {
                None
            } else {
                Some(Entry { user, action })
            }
        })
        .collect()
}

/// Groups actions by user.
///
/// Users appear in the order of their first entry, and each user's actions
/// keep their original order.
pub fn group_by_user<'a>(entries: &[Entry<'a>]) -> Vec<(&'a str, Vec<&'a str>)> {
    let mut index: HashMap<&'a str, usize> = HashMap::new();
    let mut groups: Vec<(&'a str, Vec<&'a str>)> = Vec::new();

    for entry in entries {
        let slot = *index.entry(entry.user).or_insert_with(|| {
            groups.push((entry.user, Vec::new()));
            groups.len() - 1
        });
        groups[slot].1.push(entry.action);
    }

    groups
}

/// Returns the user with the most entries, or `None` if there are no entries.
///
/// Ties are broken in favour of the user whose first entry appears earliest.
pub fn most_active<'a>(entries: &[Entry<'a>]) -> Option<&'a str> {
    let mut best: Option<(&'a str, usize)> = None;

    for (user, actions) in group_by_user(entries) {
        let count = actions.len();
        match best {
            Some((_, best_count)) if count <= best_count => {}
            _ => best = Some((user, count)),
        }
    }

    best.map(|(user, _)| user)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
alice opened report.pdf
bob logged in
alice edited report.pdf

bob   logged out
carol deleted temp.txt
alice closed report.pdf
";

    #[test]
    fn parse_basic() {
        let entries = parse(LOG);
        assert_eq!(entries.len(), 6);
        assert_eq!(
            entries[0],
            Entry { user: "alice", action: "opened report.pdf" }
        );
        assert_eq!(entries[3], Entry { user: "bob", action: "logged out" });
    }

    #[test]
    fn parse_skips_blank_and_user_only_lines() {
        let entries = parse("\n   \nalice\n  bob  \ncarol ran\n");
        assert_eq!(entries, vec![Entry { user: "carol", action: "ran" }]);
    }

    #[test]
    fn parse_handles_crlf_and_tabs() {
        let entries = parse("alice\topened x\r\nbob closed y\r\n");
        assert_eq!(
            entries,
            vec![
                Entry { user: "alice", action: "opened x" },
                Entry { user: "bob", action: "closed y" },
            ]
        );
    }

    #[test]
    fn parse_empty() {
        assert!(parse("").is_empty());
    }

    #[test]
    fn group_preserves_order() {
        let entries = parse(LOG);
        let groups = group_by_user(&entries);
        assert_eq!(
            groups,
            vec![
                (
                    "alice",
                    vec!["opened report.pdf", "edited report.pdf", "closed report.pdf"]
                ),
                ("bob", vec!["logged in", "logged out"]),
                ("carol", vec!["deleted temp.txt"]),
            ]
        );
    }

    #[test]
    fn group_empty() {
        assert!(group_by_user(&[]).is_empty());
    }

    #[test]
    fn most_active_basic() {
        let entries = parse(LOG);
        assert_eq!(most_active(&entries), Some("alice"));
    }

    #[test]
    fn most_active_tie_prefers_first_seen() {
        let entries = parse("bob a\nalice b\nalice c\nbob d\n");
        assert_eq!(most_active(&entries), Some("bob"));
    }

    #[test]
    fn most_active_empty() {
        assert_eq!(most_active(&[]), None);
    }

    #[test]
    fn results_outlive_entries_vec() {
        let log = String::from("alice x\nbob y\nalice z\n");
        let top = {
            let entries = parse(&log);
            most_active(&entries)
        };
        assert_eq!(top, Some("alice"));
    }
}
```

Behaviour choices worth knowing:
- **Parsing:** Lines are split at the first whitespace, so actions can contain spaces. Blank lines and lines with a user but no action are skipped rather than treated as errors.
- **Grouping:** Users are listed in the order they first appear, and each user's actions keep their log order.
- **`most_active`:** Ties go to the user who appears first in the log.