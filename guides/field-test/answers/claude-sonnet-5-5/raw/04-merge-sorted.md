```rust
//! Merging of already-sorted sequences.
//!
//! All merges are stable: when elements compare equal, they keep their
//! original relative order, with elements from earlier inputs placed first.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Merges two slices sorted in ascending order into one sorted Vec.
/// Equal elements from `a` come before equal elements from `b`.
pub fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);

    while i < a.len() && j < b.len() {
        // Take from `b` only when strictly smaller, so ties favor `a`.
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
    let mut a = a.into_iter();
    let mut b = b.into_iter();

    // Each element's key is computed exactly once.
    let keyed = |x: T| (key(&x), x);
    let mut head_a = a.next().map(keyed);
    let mut head_b = b.next().map(keyed);

    loop {
        match (head_a.take(), head_b.take()) {
            (Some((ka, xa)), Some((kb, xb))) => {
                // Take from `b` only when strictly smaller, so ties favor `a`.
                if kb < ka {
                    out.push(xb);
                    head_a = Some((ka, xa));
                    head_b = b.next().map(keyed);
                } else {
                    out.push(xa);
                    head_a = a.next().map(keyed);
                    head_b = Some((kb, xb));
                }
            }
            (Some((_, xa)), None) => {
                out.push(xa);
                out.extend(a);
                break;
            }
            (None, Some((_, xb))) => {
                out.push(xb);
                out.extend(b);
                break;
            }
            (None, None) => break,
        }
    }

    out
}

/// Heap entry for `merge_all`: the current head of one input list.
///
/// Ordering is reversed so that `BinaryHeap` (a max-heap) yields the
/// smallest value first, and among equal values the lowest list index first.
struct HeapEntry<T> {
    value: T,
    list: usize,
}

impl<T: Ord> Ord for HeapEntry<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .value
            .cmp(&self.value)
            .then_with(|| other.list.cmp(&self.list))
    }
}

impl<T: Ord> PartialOrd for HeapEntry<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord> PartialEq for HeapEntry<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T: Ord> Eq for HeapEntry<T> {}

/// Merges any number of Vecs, each sorted in ascending order, into one sorted Vec.
/// Equal elements keep the order of the lists they came from (earlier lists first).
pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T> {
    let total = lists.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(total);

    let mut iters: Vec<std::vec::IntoIter<T>> = lists.into_iter().map(Vec::into_iter).collect();
    let mut heap = BinaryHeap::with_capacity(iters.len());

    for (list, it) in iters.iter_mut().enumerate() {
        if let Some(value) = it.next() {
            heap.push(HeapEntry { value, list });
        }
    }

    while let Some(HeapEntry { value, list }) = heap.pop() {
        out.push(value);
        if heap.is_empty() {
            // Only one list remains; append the rest of it directly.
            out.extend(&mut iters[list]);
            break;
        }
        if let Some(value) = iters[list].next() {
            heap.push(HeapEntry { value, list });
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares by `key` only, so `tag` reveals where an element came from.
    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Tagged {
        key: i32,
        tag: &'static str,
    }

    impl Ord for Tagged {
        fn cmp(&self, other: &Self) -> Ordering {
            self.key.cmp(&other.key)
        }
    }

    impl PartialOrd for Tagged {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    fn t(key: i32, tag: &'static str) -> Tagged {
        Tagged { key, tag }
    }

    fn tags(v: &[Tagged]) -> Vec<&'static str> {
        v.iter().map(|x| x.tag).collect()
    }

    #[test]
    fn merge_basic() {
        assert_eq!(merge(&[1, 3, 5], &[2, 4, 6]), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(merge(&[1, 2], &[3, 4, 5]), vec![1, 2, 3, 4, 5]);
        assert_eq!(merge(&[4, 5], &[1, 2, 3]), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn merge_empty() {
        let empty: [i32; 0] = [];
        assert_eq!(merge(&empty, &empty), Vec::<i32>::new());
        assert_eq!(merge(&[1, 2], &empty), vec![1, 2]);
        assert_eq!(merge(&empty, &[1, 2]), vec![1, 2]);
    }

    #[test]
    fn merge_is_stable() {
        let a = [t(1, "a1"), t(2, "a2"), t(2, "a3")];
        let b = [t(1, "b1"), t(2, "b2"), t(3, "b3")];
        let out = merge(&a, &b);
        assert_eq!(tags(&out), ["a1", "b1", "a2", "a3", "b2", "b3"]);
    }

    #[test]
    fn merge_by_key_basic_and_stable() {
        let a = vec![(1, 'a'), (3, 'b'), (3, 'c')];
        let b = vec![(0, 'x'), (3, 'y'), (4, 'z')];
        let out = merge_by_key(a, b, |p| p.0);
        assert_eq!(
            out,
            vec![(0, 'x'), (1, 'a'), (3, 'b'), (3, 'c'), (3, 'y'), (4, 'z')]
        );
    }

    #[test]
    fn merge_by_key_non_clone_and_empty() {
        let a = vec![String::from("bb"), String::from("dddd")];
        let b: Vec<String> = vec![String::from("a"), String::from("ccc")];
        let out = merge_by_key(a, b, |s| s.len());
        assert_eq!(out, ["a", "bb", "ccc", "dddd"]);

        let out = merge_by_key(Vec::new(), vec![String::from("x")], |s| s.len());
        assert_eq!(out, ["x"]);
        let out: Vec<String> = merge_by_key(Vec::new(), Vec::new(), |s| s.len());
        assert!(out.is_empty());
    }

    #[test]
    fn merge_by_key_calls_key_once_per_element() {
        use std::cell::Cell;
        let calls = Cell::new(0);
        let out = merge_by_key(vec![1, 3, 5, 7], vec![2, 4, 6], |x| {
            calls.set(calls.get() + 1);
            *x
        });
        assert_eq!(out, vec![1, 2, 3, 4, 5, 6, 7]);
        assert!(calls.get() <= 7);
    }

    #[test]
    fn merge_all_basic() {
        let out = merge_all(vec![vec![1, 4, 7], vec![2, 5, 8], vec![3, 6, 9]]);
        assert_eq!(out, (1..=9).collect::<Vec<_>>());
    }

    #[test]
    fn merge_all_edge_cases() {
        assert_eq!(merge_all::<i32>(vec![]), Vec::<i32>::new());
        assert_eq!(merge_all::<i32>(vec![vec![], vec![]]), Vec::<i32>::new());
        assert_eq!(merge_all(vec![vec![], vec![1, 2], vec![]]), vec![1, 2]);
        assert_eq!(merge_all(vec![vec![5, 6, 7]]), vec![5, 6, 7]);
    }

    #[test]
    fn merge_all_is_stable() {
        let lists = vec![
            vec![t(1, "a1"), t(2, "a2"), t(2, "a3")],
            vec![t(1, "b1"), t(2, "b2")],
            vec![t(0, "c0"), t(1, "c1"), t(2, "c2")],
        ];
        let out = merge_all(lists);
        assert_eq!(
            tags(&out),
            ["c0", "a1", "b1", "c1", "a2", "a3", "b2", "c2"]
        );
    }

    #[test]
    fn merge_all_matches_stable_sort() {
        let lists: Vec<Vec<Tagged>> = vec![
            vec![t(0, "a0"), t(3, "a1"), t(3, "a2"), t(9, "a3")],
            vec![t(3, "b0"), t(4, "b1")],
            vec![],
            vec![t(0, "d0"), t(0, "d1"), t(9, "d2"), t(10, "d3")],
        ];
        let mut expected: Vec<Tagged> = lists.iter().flatten().cloned().collect();
        expected.sort(); // stable sort: preserves list order for equal keys
        let out = merge_all(lists);
        assert_eq!(tags(&out), tags(&expected));
    }
}
```