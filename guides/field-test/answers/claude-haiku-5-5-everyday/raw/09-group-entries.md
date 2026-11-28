```rust
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub user: &'a str,
    pub action: &'a str,
}

/// Parses an activity log with one entry per line.
///
/// Each line has the form `<user> <action...>`. The user is the first
/// whitespace-delimited token, and the action is the rest of the line with
/// surrounding whitespace trimmed. Blank lines and lines without an action
/// are skipped.
pub fn parse(log: &str) -> Vec<Entry<'_>> {
    log.lines()
        .filter_map(|line| {
            let line = line.trim();
            let (user, action) = line.split_once(char::is_whitespace)?;
            let action = action.trim_start();
            if action.is_empty() {
                return None;
            }
            Some(Entry { user, action })
        })
        .collect()
}

/// Groups actions by user.
///
/// Users appear in the order they first occur in `entries`, and each user's
/// actions keep their original order.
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

/// Returns the user with the most entries, or `None` if `entries` is empty.
///
/// Ties go to the user who first appears in `entries`.
pub fn most_active<'a>(entries: &[Entry<'a>]) -> Option<&'a str> {
    let mut best: Option<(&'a str, usize)> = None;

    for (user, actions) in group_by_user(entries) {
        let count = actions.len();
        match best {
            Some((_, best_count)) if best_count >= count => {}
            _ => best = Some((user, count)),
        }
    }

    best.map(|(user, _)| user)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "alice opened report.pdf\n\
                       bob edited notes.txt\n\
                       \n\
                       alice saved report.pdf\n\
                       carol\n\
                       alice   closed report.pdf  \n";

    #[test]
    fn parse_skips_blank_and_actionless_lines() {
        let entries = parse(LOG);
        assert_eq!(entries.len(), 4);
        assert_eq!(
            entries[0],
            Entry { user: "alice", action: "opened report.pdf" }
        );
        assert_eq!(
            entries[3],
            Entry { user: "alice", action: "closed report.pdf" }
        );
    }

    #[test]
    fn group_by_user_preserves_first_seen_order() {
        let groups = group_by_user(&parse(LOG));
        assert_eq!(
            groups,
            vec![
                ("alice", vec!["opened report.pdf", "saved report.pdf", "closed report.pdf"]),
                ("bob", vec!["edited notes.txt"]),
            ]
        );
    }

    #[test]
    fn most_active_picks_highest_count() {
        assert_eq!(most_active(&parse(LOG)), Some("alice"));
    }

    #[test]
    fn most_active_breaks_ties_by_first_appearance() {
        let entries = parse("bob x\nalice y\n");
        assert_eq!(most_active(&entries), Some("bob"));
    }

    #[test]
    fn empty_input() {
        assert!(parse("").is_empty());
        assert!(group_by_user(&[]).is_empty());
        assert_eq!(most_active(&[]), None);
    }
}
```