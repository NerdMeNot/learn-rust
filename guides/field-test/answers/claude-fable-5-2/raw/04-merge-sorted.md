```rust
//! Functions for merging sequences that are already sorted.
//!
//! All merges are stable: when elements compare equal, those from earlier
//! inputs come first, and the relative order within each input is preserved.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Merges two slices sorted in ascending order into one sorted Vec.
/// Equal elements from `a` come before equal elements from `b`.
pub fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);

    while i < a.len() && j < b.len() {
        // Take from `b` only when it is strictly smaller, so ties favor `a`.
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

/// Merges two Vecs sorted (ascending) by `key` into one Vec sorted by `key`.
/// Elements with equal keys keep their order, those from `a` first.
pub fn merge_by_key<T, K: Ord>(a: Vec<T>, b: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut a = a.into_iter().peekable();
    let mut b = b.into_iter().peekable();

    while let (Some(x), Some(y)) = (a.peek(), b.peek()) {
        // Take from `b` only when its key is strictly smaller, so ties favor `a`.
        let next = if key(y) < key(x) { b.next() } else { a.next() };
        out.extend(next);
    }

    out.extend(a);
    out.extend(b);
    out
}

/// Merges any number of Vecs, each sorted in ascending order, into one sorted Vec.
/// Equal elements keep the order of the lists they came from (earlier lists first).
pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T> {
    let total: usize = lists.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(total);

    let mut iters: Vec<std::vec::IntoIter<T>> =
        lists.into_iter().map(Vec::into_iter).collect();

    // Min-heap holding at most one element (the current head) per list.
    // Ordering by (element, list index) breaks ties in favor of earlier
    // lists; since only one element per list is in the heap at a time,
    // the order within each list is preserved as well.
    let mut heap: BinaryHeap<Reverse<(T, usize)>> = BinaryHeap::with_capacity(iters.len());

    for (idx, it) in iters.iter_mut().enumerate() {
        if let Some(item) = it.next() {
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
    use std::cmp::Ordering;

    /// Compares by `k` only; `tag` records where the element came from.
    #[derive(Debug, Clone)]
    struct Tagged {
        k: i32,
        tag: &'static str,
    }

    impl PartialEq for Tagged {
        fn eq(&self, other: &Self) -> bool {
            self.k == other.k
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
            self.k.cmp(&other.k)
        }
    }

    fn t(k: i32, tag: &'static str) -> Tagged {
        Tagged { k, tag }
    }

    fn tags(v: &[Tagged]) -> Vec<&'static str> {
        v.iter().map(|x| x.tag).collect()
    }

    #[test]
    fn merge_basic() {
        assert_eq!(merge(&[1, 3, 5], &[2, 4, 6]), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(merge(&[1, 2], &[]), vec![1, 2]);
        assert_eq!(merge(&[], &[1, 2]), vec![1, 2]);
        assert_eq!(merge::<i32>(&[], &[]), Vec::<i32>::new());
        assert_eq!(merge(&[5, 6], &[1, 2]), vec![1, 2, 5, 6]);
    }

    #[test]
    fn merge_is_stable() {
        let a = [t(1, "a0"), t(2, "a1"), t(2, "a2")];
        let b = [t(1, "b0"), t(2, "b1"), t(3, "b2")];
        let m = merge(&a, &b);
        assert_eq!(tags(&m), ["a0", "b0", "a1", "a2", "b1", "b2"]);
    }

    #[test]
    fn merge_by_key_basic_and_stable() {
        let a = vec![(1, "a0"), (2, "a1"), (2, "a2")];
        let b = vec![(0, "b0"), (2, "b1"), (3, "b2")];
        let m = merge_by_key(a, b, |p| p.0);
        let got: Vec<_> = m.iter().map(|p| p.1).collect();
        assert_eq!(got, ["b0", "a0", "a1", "a2", "b1", "b2"]);

        assert_eq!(merge_by_key(vec![], vec![1, 2], |x| *x), vec![1, 2]);
        assert_eq!(merge_by_key(vec![1, 2], vec![], |x| *x), vec![1, 2]);
    }

    #[test]
    fn merge_by_key_non_clone_elements() {
        let a = vec![String::from("a"), String::from("ccc")];
        let b = vec![String::from("bb"), String::from("dddd")];
        let m = merge_by_key(a, b, |s| s.len());
        assert_eq!(m, ["a", "bb", "ccc", "dddd"]);
    }

    #[test]
    fn merge_all_basic() {
        let lists = vec![vec![1, 4, 7], vec![], vec![2, 5, 8], vec![0, 3, 6, 9]];
        assert_eq!(merge_all(lists), (0..10).collect::<Vec<_>>());
        assert_eq!(merge_all::<i32>(vec![]), Vec::<i32>::new());
        assert_eq!(merge_all::<i32>(vec![vec![], vec![]]), Vec::<i32>::new());
        assert_eq!(merge_all(vec![vec![1, 2, 3]]), vec![1, 2, 3]);
    }

    #[test]
    fn merge_all_is_stable() {
        let lists = vec![
            vec![t(1, "x0"), t(2, "x1"), t(2, "x2")],
            vec![t(1, "y0"), t(2, "y1")],
            vec![t(0, "z0"), t(1, "z1"), t(2, "z2")],
        ];
        let m = merge_all(lists);
        assert_eq!(
            tags(&m),
            ["z0", "x0", "y0", "z1", "x1", "x2", "y1", "z2"]
        );
    }
}
```