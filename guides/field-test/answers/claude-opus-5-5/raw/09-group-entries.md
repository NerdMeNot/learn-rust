```rust
//! Summarise an activity log where each line is `<user> <action...>`.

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
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| match line.split_once(char::is_whitespace) {
            Some((user, rest)) => Entry {
                user,
                action: rest.trim(),
            },
            None => Entry {
                user: line,
                action: "",
            },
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

    // `counts` is in first-appearance order; only replace on a strictly
    // greater count so the earliest user wins ties.
    let mut best: Option<(&'a str, usize)> = None;
    for &(user, count) in &counts {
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

    #[test]
    fn parses_lines() {
        let log = "  alice opened report.pdf  \n\n\tbob   saved   notes.txt \ncarol\n   \n";
        let entries = parse(log);
        assert_eq!(
            entries,
            vec![
                Entry { user: "alice", action: "opened report.pdf" },
                Entry { user: "bob", action: "saved   notes.txt" },
                Entry { user: "carol", action: "" },
            ]
        );
    }

    #[test]
    fn parses_empty_log() {
        assert!(parse("").is_empty());
        assert!(parse("   \n\t\n").is_empty());
    }

    #[test]
    fn groups_in_order() {
        let entries = parse("alice a1\nbob b1\nalice a2\ncarol c1\nbob b2");
        assert_eq!(
            group_by_user(&entries),
            vec![
                ("alice", vec!["a1", "a2"]),
                ("bob", vec!["b1", "b2"]),
                ("carol", vec!["c1"]),
            ]
        );
    }

    #[test]
    fn most_active_picks_max_and_first_on_tie() {
        assert_eq!(most_active(&[]), None);

        let entries = parse("alice x\nbob y\nbob z\nalice w");
        assert_eq!(most_active(&entries), Some("alice"));

        let entries = parse("alice x\nbob y\nbob z");
        assert_eq!(most_active(&entries), Some("bob"));
    }

    #[test]
    fn results_outlive_entries_vec() {
        let log = String::from("alice x\nbob y");
        let user = {
            let entries = parse(&log);
            most_active(&entries)
        };
        assert_eq!(user, Some("alice"));
    }
}
```