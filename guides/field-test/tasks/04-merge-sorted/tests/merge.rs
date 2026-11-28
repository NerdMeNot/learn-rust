use std::cmp::Ordering;

use solution::{merge, merge_all, merge_by_key};

/// Ordered by `key` only, so two items can be equal and still be told apart by `tag`.
#[derive(Debug, Clone)]
struct Tagged {
    key: u32,
    tag: &'static str,
}

impl PartialEq for Tagged {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}
impl Eq for Tagged {}
impl PartialOrd for Tagged {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Tagged {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

fn t(key: u32, tag: &'static str) -> Tagged {
    Tagged { key, tag }
}

fn tags(items: &[Tagged]) -> Vec<&'static str> {
    items.iter().map(|x| x.tag).collect()
}

/// Deliberately not Clone: the functions that take Vecs by value do not need to copy.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Job {
    priority: u32,
    name: String,
}

fn job(priority: u32, name: &str) -> Job {
    Job {
        priority,
        name: name.to_owned(),
    }
}

fn names(jobs: &[Job]) -> Vec<&str> {
    jobs.iter().map(|j| j.name.as_str()).collect()
}

/// Ordered by `key` only, and not Clone.
#[derive(Debug)]
struct Keyed {
    key: u32,
    tag: String,
}

impl PartialEq for Keyed {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}
impl Eq for Keyed {}
impl PartialOrd for Keyed {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Keyed {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

fn k(key: u32, tag: &str) -> Keyed {
    Keyed {
        key,
        tag: tag.to_owned(),
    }
}

#[test]
fn merge_interleaves_two_sorted_slices() {
    assert_eq!(
        merge(&[1, 4, 6, 9], &[2, 3, 7, 10, 11]),
        vec![1, 2, 3, 4, 6, 7, 9, 10, 11]
    );
}

#[test]
fn merge_with_an_empty_side() {
    assert_eq!(merge::<i32>(&[], &[]), Vec::<i32>::new());
    assert_eq!(merge(&[1, 2], &[]), vec![1, 2]);
    assert_eq!(merge(&[], &[3, 4]), vec![3, 4]);
}

#[test]
fn merge_keeps_duplicates() {
    assert_eq!(merge(&[1, 1, 2], &[1, 2, 2]), vec![1, 1, 1, 2, 2, 2]);
}

#[test]
fn merge_puts_equal_elements_from_a_first() {
    let a = [t(1, "a1"), t(2, "a2"), t(2, "a3")];
    let b = [t(1, "b1"), t(2, "b2"), t(3, "b3")];
    assert_eq!(
        tags(&merge(&a, &b)),
        vec!["a1", "b1", "a2", "a3", "b2", "b3"]
    );
}

#[test]
fn merge_of_strings() {
    assert_eq!(
        merge(&["apple", "cherry"], &["banana", "date"]),
        vec!["apple", "banana", "cherry", "date"]
    );
    let a = vec![String::from("b"), String::from("d")];
    let b = vec![String::from("a"), String::from("c")];
    assert_eq!(merge(&a, &b), vec!["a", "b", "c", "d"]);
}

#[test]
fn merge_of_negative_and_extreme_values() {
    assert_eq!(
        merge(&[i64::MIN, -1, 0], &[-5, i64::MAX]),
        vec![i64::MIN, -5, -1, 0, i64::MAX]
    );
}

#[test]
fn merge_by_key_sorts_by_the_key() {
    let a = vec![job(1, "lint"), job(5, "deploy")];
    let b = vec![job(2, "test"), job(3, "build"), job(9, "notify")];
    let merged = merge_by_key(a, b, |j| j.priority);
    assert_eq!(
        names(&merged),
        vec!["lint", "test", "build", "deploy", "notify"]
    );
}

#[test]
fn merge_by_key_keeps_order_of_equal_keys_with_a_first() {
    let a = vec![job(1, "a1"), job(2, "a2"), job(2, "a3")];
    let b = vec![job(1, "b1"), job(2, "b2")];
    let merged = merge_by_key(a, b, |j| j.priority);
    assert_eq!(names(&merged), vec!["a1", "b1", "a2", "a3", "b2"]);
}

#[test]
fn merge_by_key_works_for_types_that_are_not_clone() {
    let merged = merge_by_key(vec![job(3, "x")], vec![job(1, "y")], |j| j.priority);
    assert_eq!(merged, vec![job(1, "y"), job(3, "x")]);
}

#[test]
fn merge_by_key_with_empty_sides() {
    let empty: Vec<Job> = Vec::new();
    assert!(merge_by_key(Vec::new(), Vec::new(), |j: &Job| j.priority).is_empty());
    assert_eq!(
        names(&merge_by_key(vec![job(1, "only")], empty, |j| j.priority)),
        vec!["only"]
    );
}

#[test]
fn merge_by_key_with_a_computed_key() {
    // Sorted by length, descending, by using Reverse as the key.
    let a = vec![String::from("ccc"), String::from("a")];
    let b = vec![String::from("dddd"), String::from("bb")];
    let merged = merge_by_key(a, b, |s| std::cmp::Reverse(s.len()));
    assert_eq!(merged, vec!["dddd", "ccc", "bb", "a"]);
}

#[test]
fn merge_all_of_no_lists_is_empty() {
    assert!(merge_all::<i32>(Vec::new()).is_empty());
    assert!(merge_all::<i32>(vec![Vec::new(), Vec::new()]).is_empty());
}

#[test]
fn merge_all_merges_many_lists() {
    let lists = vec![
        vec![1, 5, 9],
        vec![],
        vec![2, 6],
        vec![0, 3, 4, 7, 8],
        vec![10],
    ];
    assert_eq!(merge_all(lists), (0..=10).collect::<Vec<_>>());
}

#[test]
fn merge_all_of_one_list_is_that_list() {
    assert_eq!(merge_all(vec![vec![1, 2, 3]]), vec![1, 2, 3]);
}

#[test]
fn merge_all_keeps_list_order_for_equal_elements() {
    let lists = vec![
        vec![k(1, "l0a"), k(2, "l0b")],
        vec![k(1, "l1a"), k(1, "l1b"), k(3, "l1c")],
        vec![k(0, "l2a"), k(2, "l2b")],
    ];
    let merged = merge_all(lists);
    let got: Vec<&str> = merged.iter().map(|x| x.tag.as_str()).collect();
    assert_eq!(got, vec!["l2a", "l0a", "l1a", "l1b", "l0b", "l2b", "l1c"]);
}

#[test]
fn merge_all_works_for_types_that_are_not_clone() {
    let merged = merge_all(vec![vec![job(2, "b")], vec![job(1, "a"), job(3, "c")]]);
    assert_eq!(names(&merged), vec!["a", "b", "c"]);
}

#[test]
fn merge_all_of_larger_inputs_is_sorted() {
    let lists: Vec<Vec<u32>> = (0..50)
        .map(|i| (0..1000).map(|n| n * 50 + i).collect())
        .collect();
    let merged = merge_all(lists);
    assert_eq!(merged, (0..50_000).collect::<Vec<u32>>());
}
