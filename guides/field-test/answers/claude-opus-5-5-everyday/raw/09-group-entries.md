```rust
//! Summarise a simple activity log.
//!
//! Each non-blank line of the log is a user name, then whitespace, then a
//! free-form action, e.g. `alice opened report.pdf`.
//!
//! Parsing rules:
//! - Leading and trailing whitespace on each line is ignored.
//! - The user is everything up to the first whitespace character.
//! - The action is the rest of the line with surrounding whitespace trimmed.
//!   Inner whitespace in the action is kept as written.
//! - Blank lines, and lines with a user but no action, are skipped.
//!
//! Ordering rules:
//! - [`group_by_user`] lists users in order of first appearance, and each
//!   user's actions in log order.
//! - [`most_active`] breaks ties in favour of the user who appears first.

use std::collections::HashMap;

/// One parsed log line. Both fields borrow from the original log text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub user: &'a str,
    pub action: &'a str,
}

/// Parses a log into entries, skipping blank or malformed lines.
pub fn parse(log: &str) -> Vec<Entry<'_>> {
    log.lines().filter_map(parse_line).collect()
}

fn parse_line(line: &str) -> Option<Entry<'_>> {
    let line = line.trim();
    let split = line.find(char::is_whitespace)?;
    let (user, rest) = line.split_at(split);
    let action = rest.trim();
    if action.is_empty() {
        return None;
    }
    Some(Entry { user, action })
}

/// Groups actions by user, preserving first-appearance order of users and
/// log order of each user's actions.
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

/// Returns the user with the most entries, or `None` if there are none.
/// Ties go to the user who appears first in the log.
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

    fn e<'a>(user: &'a str, action: &'a str) -> Entry<'a> {
        Entry { user, action }
    }

    #[test]
    fn parses_basic_lines() {
        let log = "alice opened report.pdf\nbob closed tab";
        assert_eq!(
            parse(log),
            vec![e("alice", "opened report.pdf"), e("bob", "closed tab")]
        );
    }

    #[test]
    fn skips_blank_and_malformed_lines() {
        let log = "\n   \nalice\nbob   \n  carol   saved   file.txt  \r\n";
        assert_eq!(parse(log), vec![e("carol", "saved   file.txt")]);
    }

    #[test]
    fn handles_tabs_and_crlf() {
        let log = "alice\topened x\r\nbob deleted y\r\n";
        assert_eq!(parse(log), vec![e("alice", "opened x"), e("bob", "deleted y")]);
    }

    #[test]
    fn empty_log() {
        assert!(parse("").is_empty());
        assert!(group_by_user(&[]).is_empty());
        assert_eq!(most_active(&[]), None);
    }

    #[test]
    fn groups_in_first_appearance_order() {
        let entries = parse("bob a\nalice b\nbob c\ncarol d\nalice e");
        assert_eq!(
            group_by_user(&entries),
            vec![
                ("bob", vec!["a", "c"]),
                ("alice", vec!["b", "e"]),
                ("carol", vec!["d"]),
            ]
        );
    }

    #[test]
    fn most_active_picks_highest_count() {
        let entries = parse("alice a\nbob b\nbob c\ncarol d");
        assert_eq!(most_active(&entries), Some("bob"));
    }

    #[test]
    fn most_active_tie_goes_to_first_seen() {
        let entries = parse("carol a\nalice b\nalice c\ncarol d");
        assert_eq!(most_active(&entries), Some("carol"));
    }

    #[test]
    fn results_borrow_from_input() {
        let log = String::from("alice opened x");
        let entries = parse(&log);
        let user = most_active(&entries).unwrap();
        assert!(log.as_ptr() as usize <= user.as_ptr() as usize);
    }
}
```