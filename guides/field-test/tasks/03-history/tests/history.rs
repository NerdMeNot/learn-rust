use solution::History;

fn filled(capacity: usize, entries: &[&str]) -> History {
    let mut h = History::new(capacity);
    for e in entries {
        h.push(e);
    }
    h
}

fn all(h: &History) -> Vec<&str> {
    h.iter().collect()
}

#[test]
fn a_new_history_is_empty() {
    let h = History::new(10);
    assert!(h.is_empty());
    assert_eq!(h.len(), 0);
    assert_eq!(h.latest(), None);
    assert_eq!(h.back(0), None);
    assert!(all(&h).is_empty());
    assert!(h.search("").is_empty());
}

#[test]
fn latest_is_the_last_push() {
    let h = filled(10, &["ls", "cd src"]);
    assert_eq!(h.latest(), Some("cd src"));
    assert_eq!(h.len(), 2);
}

#[test]
fn iter_is_oldest_first() {
    let h = filled(10, &["one", "two", "three"]);
    assert_eq!(all(&h), vec!["one", "two", "three"]);
}

#[test]
fn a_repeat_of_the_latest_entry_is_not_added() {
    let h = filled(10, &["ls", "ls", "ls"]);
    assert_eq!(all(&h), vec!["ls"]);
}

#[test]
fn an_earlier_entry_can_be_added_again() {
    let h = filled(10, &["ls", "pwd", "ls"]);
    assert_eq!(all(&h), vec!["ls", "pwd", "ls"]);
}

#[test]
fn the_oldest_entry_is_dropped_when_full() {
    let h = filled(3, &["a", "b", "c", "d", "e"]);
    assert_eq!(all(&h), vec!["c", "d", "e"]);
    assert_eq!(h.len(), 3);
}

#[test]
fn a_repeat_of_the_latest_does_not_evict_anything() {
    let h = filled(2, &["a", "b", "b"]);
    assert_eq!(all(&h), vec!["a", "b"]);
}

#[test]
fn capacity_zero_keeps_nothing() {
    let h = filled(0, &["a", "b"]);
    assert!(h.is_empty());
    assert_eq!(h.latest(), None);
    assert_eq!(h.back(0), None);
}

#[test]
fn capacity_one_keeps_the_latest() {
    let h = filled(1, &["a", "b", "c"]);
    assert_eq!(all(&h), vec!["c"]);
}

#[test]
fn back_counts_from_the_latest() {
    let h = filled(10, &["a", "b", "c"]);
    assert_eq!(h.back(0), Some("c"));
    assert_eq!(h.back(1), Some("b"));
    assert_eq!(h.back(2), Some("a"));
}

#[test]
fn back_past_the_oldest_entry_is_none() {
    let h = filled(10, &["a", "b", "c"]);
    assert_eq!(h.back(3), None);
    assert_eq!(h.back(100), None);
    assert_eq!(h.back(usize::MAX), None);
}

#[test]
fn search_is_most_recent_first() {
    let h = filled(10, &["git status", "ls", "git add .", "git commit"]);
    assert_eq!(
        h.search("git"),
        vec!["git commit", "git add .", "git status"]
    );
}

#[test]
fn search_lists_each_entry_once_at_its_most_recent_use() {
    let h = filled(10, &["make", "make test", "ls", "make", "cd", "make test"]);
    assert_eq!(h.search("make"), vec!["make test", "make"]);
}

#[test]
fn search_with_an_empty_prefix_lists_every_distinct_entry() {
    let h = filled(10, &["a", "b", "a", "c"]);
    assert_eq!(h.search(""), vec!["c", "a", "b"]);
}

#[test]
fn search_with_no_match_is_empty() {
    let h = filled(10, &["ls", "pwd"]);
    assert!(h.search("git").is_empty());
}

#[test]
fn search_handles_non_ascii_entries_and_prefixes() {
    let h = filled(10, &["é", "über alles", "ünïcode", "日本", "a"]);
    assert_eq!(h.search("ü"), vec!["ünïcode", "über alles"]);
    assert_eq!(h.search("u"), Vec::<&str>::new());
    assert_eq!(h.search("日"), vec!["日本"]);
    assert_eq!(h.search("x"), Vec::<&str>::new());
}

#[test]
fn search_prefix_longer_than_the_entries() {
    let h = filled(10, &["ls", "é"]);
    assert!(h.search("a much longer prefix").is_empty());
}

#[test]
fn entries_are_copied_from_the_caller() {
    let mut h = History::new(5);
    {
        let typed = String::from("cargo build");
        h.push(&typed);
    }
    assert_eq!(h.latest(), Some("cargo build"));
}

#[test]
fn borrowed_results_can_be_used_together() {
    let h = filled(10, &["ls", "ls -la", "pwd"]);
    let latest = h.latest();
    let found = h.search("ls");
    let every: Vec<&str> = h.iter().collect();
    assert_eq!(latest, Some("pwd"));
    assert_eq!(found, vec!["ls -la", "ls"]);
    assert_eq!(every.len(), 3);
}

#[test]
fn many_pushes_keep_only_the_capacity() {
    let mut h = History::new(100);
    for i in 0..10_000 {
        h.push(&format!("cmd {i}"));
    }
    assert_eq!(h.len(), 100);
    assert_eq!(h.latest(), Some("cmd 9999"));
    assert_eq!(h.iter().next(), Some("cmd 9900"));
}
