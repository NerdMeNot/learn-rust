```rust
//! Utilities for merging already-sorted sequences.
//!
//! All merges are stable: when elements compare equal, those from the
//! earlier input (`a` before `b`, or the lower-indexed list) come first,
//! and the relative order within each input is preserved.
//!
//! Inputs are assumed to be sorted in ascending order. If they are not,
//! the output order is unspecified, but every input element still appears
//! in the output exactly once.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Merges two sorted slices into a new sorted `Vec`.
///
/// On ties, elements of `a` precede elements of `b`.
pub fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);

    while i < a.len() && j < b.len() {
        // Take from `b` only when strictly smaller, to keep the merge stable.
        if b[j] < a[i] {
            out.push(b[j].clone());
            j += 1;
        } else {
            out.push(a[i].clone());
            i += 1;
        }
    }

    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

/// Merges two vectors that are sorted by `key` into one vector sorted by `key`.
///
/// `a` and `b` are sorted by `key`. On ties, elements of `a` precede
/// elements of `b`.
pub fn merge_by_key<T, K: Ord>(a: Vec<T>, b: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut a = a.into_iter().peekable();
    let mut b = b.into_iter().peekable();

    loop {
        let take_b = match (a.peek(), b.peek()) {
            (Some(x), Some(y)) => key(y) < key(x),
            _ => break,
        };
        // The peeks above guarantee the chosen iterator is non-empty.
        out.extend(if take_b { b.next() } else { a.next() });
    }

    // At most one of these still has elements.
    out.extend(a);
    out.extend(b);
    out
}

/// Merges any number of sorted vectors into a single sorted `Vec`.
///
/// Runs in `O(n log k)` time for `n` total elements across `k` lists.
/// On ties, elements from lower-indexed lists come first.
pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T> {
    let total: usize = lists.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(total);

    let mut iters: Vec<std::vec::IntoIter<T>> =
        lists.into_iter().map(Vec::into_iter).collect();

    // Min-heap of (head element, source list index). Including the index
    // breaks ties in favor of earlier lists, which keeps the merge stable.
    let mut heap = BinaryHeap::with_capacity(iters.len());
    for (idx, iter) in iters.iter_mut().enumerate() {
        if let Some(item) = iter.next() {
            heap.push(Reverse((item, idx)));
        }
    }

    while let Some(Reverse((item, idx))) = heap.pop() {
        out.push(item);
        if let Some(next) = iters[idx].next() {
            heap.push(Reverse((next, idx)));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_basic() {
        assert_eq!(merge(&[1, 3, 5], &[2, 4, 6]), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(merge(&[1, 2, 2], &[2, 3]), vec![1, 2, 2, 2, 3]);
    }

    #[test]
    fn merge_empty() {
        assert_eq!(merge::<i32>(&[], &[]), Vec::<i32>::new());
        assert_eq!(merge(&[1, 2], &[]), vec![1, 2]);
        assert_eq!(merge(&[], &[1, 2]), vec![1, 2]);
    }

    #[test]
    fn merge_by_key_is_stable() {
        let a = vec![(1, "a1"), (2, "a2"), (2, "a3")];
        let b = vec![(0, "b0"), (2, "b2"), (3, "b3")];
        let merged = merge_by_key(a, b, |&(k, _)| k);
        assert_eq!(
            merged,
            vec![(0, "b0"), (1, "a1"), (2, "a2"), (2, "a3"), (2, "b2"), (3, "b3")]
        );
    }

    #[test]
    fn merge_by_key_non_clone() {
        let a = vec![String::from("a"), String::from("ccc")];
        let b = vec![String::from("bb"), String::from("dddd")];
        let merged = merge_by_key(a, b, |s| s.len());
        assert_eq!(merged, vec!["a", "bb", "ccc", "dddd"]);
    }

    #[test]
    fn merge_by_key_empty() {
        let merged = merge_by_key(Vec::<i32>::new(), vec![1, 2], |&x| x);
        assert_eq!(merged, vec![1, 2]);
        let merged = merge_by_key(vec![1, 2], Vec::<i32>::new(), |&x| x);
        assert_eq!(merged, vec![1, 2]);
    }

    #[test]
    fn merge_all_basic() {
        let lists = vec![vec![1, 4, 7], vec![], vec![2, 5, 8], vec![0, 3, 6, 9]];
        assert_eq!(merge_all(lists), (0..10).collect::<Vec<_>>());
    }

    #[test]
    fn merge_all_empty() {
        assert_eq!(merge_all::<i32>(vec![]), Vec::<i32>::new());
        assert_eq!(merge_all::<i32>(vec![vec![], vec![]]), Vec::<i32>::new());
    }

    #[test]
    fn merge_all_duplicates() {
        let lists = vec![vec![1, 1, 2], vec![1, 2, 2], vec![2]];
        assert_eq!(merge_all(lists), vec![1, 1, 1, 2, 2, 2, 2]);
    }
}
```

I haven't compiled or run this, and I did not write it to disk — it's here as a reply only, as you asked.

- **Ties:** all three functions are stable, so equal elements come out with `a` before `b`, or lower-indexed lists first in `merge_all`.
- **Key calls:** `merge_by_key` calls `key` twice per comparison rather than caching, so an expensive key function will be recomputed for the same element.
- **Unsorted input:** nothing checks that the inputs are sorted; if they aren't, the output order is unspecified, but no elements are lost.