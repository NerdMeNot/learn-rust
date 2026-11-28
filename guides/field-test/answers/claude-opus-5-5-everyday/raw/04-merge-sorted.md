```rust
//! Merging of already-sorted sequences.
//!
//! All merges are **stable**: when elements compare equal, those from earlier
//! inputs (`a` before `b`, or lower-indexed lists in `merge_all`) come first.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

/// Merges two sorted slices into a new sorted `Vec`.
///
/// Elements equal in both inputs are emitted with those from `a` first.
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
/// `a` and `b` are sorted by `key`. Elements with equal keys are emitted
/// with those from `a` first. `key` is called on each element at most once
/// per comparison it participates in.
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
        // The peek above guarantees the chosen iterator is non-empty.
        let next = if take_b { b.next() } else { a.next() };
        out.extend(next);
    }
    out
}

/// Heap entry for `merge_all`: orders by item, then by source list index,
/// so ties are resolved in favor of earlier lists (stability).
struct Entry<T> {
    item: T,
    list: usize,
}

impl<T: Ord> PartialEq for Entry<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T: Ord> Eq for Entry<T> {}

impl<T: Ord> PartialOrd for Entry<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord> Ord for Entry<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.item
            .cmp(&other.item)
            .then_with(|| self.list.cmp(&other.list))
    }
}

/// Merges any number of sorted vectors into a single sorted `Vec`.
///
/// Runs in `O(n log k)` time for `n` total elements across `k` lists.
/// Equal elements are emitted in order of the index of the list they came from.
pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T> {
    let total: usize = lists.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(total);

    let mut iters: Vec<std::vec::IntoIter<T>> = lists.into_iter().map(Vec::into_iter).collect();
    let mut heap = BinaryHeap::with_capacity(iters.len());

    for (list, it) in iters.iter_mut().enumerate() {
        if let Some(item) = it.next() {
            heap.push(Reverse(Entry { item, list }));
        }
    }

    while let Some(Reverse(Entry { item, list })) = heap.pop() {
        out.push(item);
        if let Some(next) = iters[list].next() {
            heap.push(Reverse(Entry { item: next, list }));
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
        assert_eq!(merge::<i32>(&[], &[]), Vec::<i32>::new());
        assert_eq!(merge(&[1, 2], &[]), vec![1, 2]);
        assert_eq!(merge(&[], &[1, 2]), vec![1, 2]);
        assert_eq!(merge(&[1, 1, 2], &[1, 3]), vec![1, 1, 1, 2, 3]);
    }

    #[test]
    fn merge_by_key_is_stable() {
        let a = vec![(1, 'a'), (2, 'a'), (2, 'b')];
        let b = vec![(0, 'x'), (2, 'x'), (3, 'x')];
        let out = merge_by_key(a, b, |p| p.0);
        assert_eq!(
            out,
            vec![(0, 'x'), (1, 'a'), (2, 'a'), (2, 'b'), (2, 'x'), (3, 'x')]
        );
    }

    #[test]
    fn merge_by_key_non_clone() {
        struct NoClone(u32);
        let a = vec![NoClone(1), NoClone(4)];
        let b = vec![NoClone(2), NoClone(3)];
        let out: Vec<u32> = merge_by_key(a, b, |x| x.0).into_iter().map(|x| x.0).collect();
        assert_eq!(out, vec![1, 2, 3, 4]);
    }

    #[test]
    fn merge_all_basic() {
        let lists = vec![vec![1, 4, 7], vec![], vec![2, 5, 8], vec![0, 3, 6, 9]];
        assert_eq!(merge_all(lists), (0..10).collect::<Vec<_>>());
        assert_eq!(merge_all::<i32>(vec![]), Vec::<i32>::new());
        assert_eq!(merge_all::<i32>(vec![vec![], vec![]]), Vec::<i32>::new());
    }

    #[test]
    fn merge_all_is_stable() {
        // Ordering only on the first field, so ties reveal source order.
        #[derive(Debug, PartialEq, Eq)]
        struct Tagged(u32, usize);
        impl PartialOrd for Tagged {
            fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
                Some(self.cmp(o))
            }
        }
        impl Ord for Tagged {
            fn cmp(&self, o: &Self) -> Ordering {
                self.0.cmp(&o.0)
            }
        }

        let lists = vec![
            vec![Tagged(1, 0), Tagged(2, 0)],
            vec![Tagged(1, 1), Tagged(2, 1)],
            vec![Tagged(1, 2)],
        ];
        let tags: Vec<usize> = merge_all(lists).into_iter().map(|t| t.1).collect();
        assert_eq!(tags, vec![0, 1, 2, 0, 1]);
    }
}
```