```rust
//! Merging of already-sorted sequences.
//!
//! All merges are stable: when elements compare equal, elements from earlier
//! inputs come before elements from later inputs, and the relative order
//! within each input is preserved.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Merges two sorted slices into a new sorted `Vec`.
///
/// On ties, elements from `a` come before elements from `b`.
pub fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);

    while i < a.len() && j < b.len() {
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

/// Merges two vectors that are each sorted by `key`.
///
/// On ties, elements from `a` come before elements from `b`.
pub fn merge_by_key<T, K: Ord>(a: Vec<T>, b: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut a = a.into_iter().peekable();
    let mut b = b.into_iter().peekable();

    loop {
        let take_b = match (a.peek(), b.peek()) {
            (Some(x), Some(y)) => key(y) < key(x),
            (Some(_), None) => false,
            (None, Some(_)) => true,
            (None, None) => break,
        };
        let next = if take_b { b.next() } else { a.next() };
        // `next` is always `Some` here because we peeked it above.
        out.extend(next);
    }
    out
}

/// Merges any number of sorted vectors into one sorted `Vec`.
///
/// Runs in `O(n log k)` time for `n` total elements across `k` lists.
/// On ties, elements from lists with a lower index come first.
pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T> {
    let total: usize = lists.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(total);

    let mut iters: Vec<_> = lists.into_iter().map(Vec::into_iter).collect();
    let mut heap = BinaryHeap::with_capacity(iters.len());

    for (idx, it) in iters.iter_mut().enumerate() {
        if let Some(x) = it.next() {
            heap.push(Reverse((x, idx)));
        }
    }

    while let Some(Reverse((x, idx))) = heap.pop() {
        out.push(x);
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
        assert_eq!(merge(&[1, 2, 3], &[]), vec![1, 2, 3]);
        assert_eq!(merge::<i32>(&[], &[]), Vec::<i32>::new());
        assert_eq!(merge(&[1, 1, 2], &[1, 3]), vec![1, 1, 1, 2, 3]);
    }

    #[test]
    fn merge_by_key_is_stable() {
        let a = vec![(1, 'a'), (2, 'a'), (2, 'b')];
        let b = vec![(0, 'x'), (2, 'x'), (3, 'x')];
        let merged = merge_by_key(a, b, |p| p.0);
        assert_eq!(
            merged,
            vec![(0, 'x'), (1, 'a'), (2, 'a'), (2, 'b'), (2, 'x'), (3, 'x')]
        );
    }

    #[test]
    fn merge_by_key_non_clone() {
        struct NoClone(u32);
        let a = vec![NoClone(1), NoClone(4)];
        let b = vec![NoClone(2), NoClone(3)];
        let merged: Vec<u32> = merge_by_key(a, b, |n| n.0).into_iter().map(|n| n.0).collect();
        assert_eq!(merged, vec![1, 2, 3, 4]);
    }

    #[test]
    fn merge_all_basic() {
        let lists = vec![vec![1, 4, 7], vec![], vec![2, 5, 8], vec![0, 3, 6, 9]];
        assert_eq!(merge_all(lists), (0..10).collect::<Vec<_>>());
        assert_eq!(merge_all::<i32>(vec![]), Vec::<i32>::new());
        assert_eq!(merge_all(vec![Vec::<i32>::new(), vec![]]), Vec::<i32>::new());
    }

    #[test]
    fn merge_all_with_duplicates() {
        let lists = vec![vec![1, 2, 2], vec![2, 3], vec![1]];
        assert_eq!(merge_all(lists), vec![1, 1, 2, 2, 2, 3]);
    }
}
```