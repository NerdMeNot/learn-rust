```rust
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub user: &'a str,
    pub action: &'a str,
}

/// One Entry per non-blank line. Whitespace at the start and end of a line is ignored.
/// The user is the first whitespace-separated word; the action is the rest of the line
/// with surrounding whitespace removed ("" if there is none). Entries borrow from `log`.
pub fn parse(log: &str) -> Vec<Entry<'_>> {
    log.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            let (user, action) = match line.split_once(char::is_whitespace) {
                Some((user, rest)) => (user, rest.trim()),
                None => (line, ""),
            };
            Some(Entry { user, action })
        })
        .collect()
}

/// Each user with their actions: users in order of first appearance, actions in log order.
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

/// The user with the most entries; on a tie, the one who appears first.
/// None if there are no entries.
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

    // `counts` is in order of first appearance, so only a strictly greater
    // count replaces the current best; ties keep the earlier user.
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

    #[test]
    fn parse_handles_blank_lines_and_whitespace() {
        let log = "  alice opened report.pdf  \n\n   \nbob\n\tcarol   closed   the door \r\n";
        assert_eq!(
            parse(log),
            vec![
                Entry { user: "alice", action: "opened report.pdf" },
                Entry { user: "bob", action: "" },
                Entry { user: "carol", action: "closed   the door" },
            ]
        );
    }

    #[test]
    fn parse_empty_log() {
        assert!(parse("").is_empty());
        assert!(parse(" \n\t\n").is_empty());
    }

    #[test]
    fn groups_in_first_appearance_order() {
        let entries = parse("bob a\nalice b\nbob c\nalice d\ncarol e");
        assert_eq!(
            group_by_user(&entries),
            vec![
                ("bob", vec!["a", "c"]),
                ("alice", vec!["b", "d"]),
                ("carol", vec!["e"]),
            ]
        );
    }

    #[test]
    fn most_active_picks_highest_count() {
        let entries = parse("alice a\nbob b\nbob c\ncarol d");
        assert_eq!(most_active(&entries), Some("bob"));
    }

    #[test]
    fn most_active_tie_goes_to_first_appearance() {
        let entries = parse("alice a\nbob b\nbob c\nalice d");
        assert_eq!(most_active(&entries), Some("alice"));
    }

    #[test]
    fn most_active_empty() {
        assert_eq!(most_active(&[]), None);
    }
}
```