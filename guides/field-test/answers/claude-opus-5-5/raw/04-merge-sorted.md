```rust
//! Merging of already-sorted sequences.
//!
//! All merges are stable: when elements compare equal, elements from earlier
//! inputs come before elements from later inputs, and elements from the same
//! input keep their relative order.

use std::cmp::{Ordering, Reverse};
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

    // Cache each head's key so `key` is called exactly once per element.
    let mut head_a = a.next().map(|x| (key(&x), x));
    let mut head_b = b.next().map(|x| (key(&x), x));

    loop {
        match (head_a.take(), head_b.take()) {
            (Some((ka, xa)), Some((kb, xb))) => {
                // Take from `b` only when strictly smaller, so ties favor `a`.
                if kb < ka {
                    out.push(xb);
                    head_a = Some((ka, xa));
                    head_b = b.next().map(|x| (key(&x), x));
                } else {
                    out.push(xa);
                    head_a = a.next().map(|x| (key(&x), x));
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

/// A heap entry: the current head of one input list, tagged with that list's
/// index. Ordering is by value, then by list index, so that among equal values
/// the one from the earliest list is popped first.
struct Head<T> {
    value: T,
    list: usize,
}

impl<T: Ord> PartialEq for Head<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T: Ord> Eq for Head<T> {}

impl<T: Ord> PartialOrd for Head<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord> Ord for Head<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.value
            .cmp(&other.value)
            .then_with(|| self.list.cmp(&other.list))
    }
}

/// Merges any number of Vecs, each sorted in ascending order, into one sorted Vec.
/// Equal elements keep the order of the lists they came from (earlier lists first).
pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T> {
    let total: usize = lists.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(total);

    let mut iters: Vec<std::vec::IntoIter<T>> = lists.into_iter().map(Vec::into_iter).collect();

    // Fast paths for trivial inputs.
    match iters.len() {
        0 => return out,
        1 => {
            out.extend(iters.pop().unwrap());
            return out;
        }
        _ => {}
    }

    // Min-heap holding at most one head per list. Because each list
    // contributes only its current head, elements from the same list are
    // emitted in their original order; ties across lists are broken by index.
    let mut heap = BinaryHeap::with_capacity(iters.len());
    for (list, it) in iters.iter_mut().enumerate() {
        if let Some(value) = it.next() {
            heap.push(Reverse(Head { value, list }));
        }
    }

    while let Some(Reverse(Head { value, list })) = heap.pop() {
        out.push(value);
        if heap.is_empty() {
            // Only one list remains; drain it directly.
            out.extend(&mut iters[list]);
            break;
        }
        if let Some(next) = iters[list].next() {
            heap.push(Reverse(Head { value: next, list }));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A value that compares only by `key`, carrying a `tag` to check stability.
    #[derive(Debug, Clone)]
    struct Tagged {
        key: i32,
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

    fn t(key: i32, tag: &'static str) -> Tagged {
        Tagged { key, tag }
    }

    fn tags(v: &[Tagged]) -> Vec<&'static str> {
        v.iter().map(|x| x.tag).collect()
    }

    #[test]
    fn merge_basic() {
        assert_eq!(merge(&[1, 3, 5], &[2, 4, 6]), vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(merge(&[1, 2, 3], &[]), vec![1, 2, 3]);
        assert_eq!(merge::<i32>(&[], &[4, 5]), vec![4, 5]);
        assert_eq!(merge::<i32>(&[], &[]), Vec::<i32>::new());
        assert_eq!(merge(&[5, 6], &[1, 2]), vec![1, 2, 5, 6]);
    }

    #[test]
    fn merge_is_stable() {
        let a = [t(1, "a1"), t(2, "a2"), t(2, "a3")];
        let b = [t(1, "b1"), t(2, "b2"), t(3, "b3")];
        let m = merge(&a, &b);
        assert_eq!(tags(&m), ["a1", "b1", "a2", "a3", "b2", "b3"]);
    }

    #[test]
    fn merge_by_key_basic_and_stable() {
        let a = vec![(1, "a1"), (3, "a3"), (3, "a3b")];
        let b = vec![(1, "b1"), (2, "b2"), (3, "b3"), (4, "b4")];
        let m = merge_by_key(a, b, |p| p.0);
        let names: Vec<_> = m.iter().map(|p| p.1).collect();
        assert_eq!(names, ["a1", "b1", "b2", "a3", "a3b", "b3", "b4"]);
    }

    #[test]
    fn merge_by_key_empty_and_non_clone() {
        // Works with non-Clone types.
        struct NoClone(i32);
        let m = merge_by_key(vec![NoClone(1), NoClone(4)], vec![NoClone(2)], |x| x.0);
        let ks: Vec<_> = m.iter().map(|x| x.0).collect();
        assert_eq!(ks, [1, 2, 4]);

        let empty: Vec<NoClone> = merge_by_key(Vec::new(), Vec::new(), |x: &NoClone| x.0);
        assert!(empty.is_empty());
    }

    #[test]
    fn merge_by_key_calls_key_once_per_element() {
        use std::cell::Cell;
        let calls = Cell::new(0);
        let m = merge_by_key(vec![1, 3, 5, 7], vec![2, 4, 6], |x| {
            calls.set(calls.get() + 1);
            *x
        });
        assert_eq!(m, [1, 2, 3, 4, 5, 6, 7]);
        // After one side runs out, the rest is appended without key calls.
        assert!(calls.get() <= 7);
    }

    #[test]
    fn merge_all_basic() {
        assert_eq!(merge_all::<i32>(vec![]), Vec::<i32>::new());
        assert_eq!(merge_all(vec![vec![1, 2, 3]]), vec![1, 2, 3]);
        assert_eq!(
            merge_all(vec![vec![1, 4, 7], vec![], vec![2, 5, 8], vec![3, 6, 9]]),
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9]
        );
        assert_eq!(merge_all(vec![Vec::<i32>::new(), vec![]]), Vec::<i32>::new());
    }

    #[test]
    fn merge_all_is_stable() {
        let lists = vec![
            vec![t(1, "a1"), t(2, "a2"), t(2, "a2b")],
            vec![t(1, "b1"), t(2, "b2")],
            vec![t(0, "c0"), t(1, "c1"), t(2, "c2")],
        ];
        let m = merge_all(lists);
        assert_eq!(
            tags(&m),
            ["c0", "a1", "b1", "c1", "a2", "a2b", "b2", "c2"]
        );
    }

    #[test]
    fn merge_all_matches_stable_sort() {
        // Deterministic pseudo-random lists, compared against a stable sort.
        let mut seed: u32 = 12345;
        let mut next = || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (seed >> 16) % 10
        };
        let mut lists: Vec<Vec<(u32, usize, usize)>> = Vec::new();
        for li in 0..6 {
            let len = next() as usize;
            let mut v: Vec<(u32, usize, usize)> = (0..len).map(|i| (next(), li, i)).collect();
            v.sort_by_key(|x| x.0);
            lists.push(v);
        }
        let mut expected: Vec<_> = lists.iter().flatten().cloned().collect();
        expected.sort_by_key(|x| x.0); // stable: preserves list order then position

        let tagged: Vec<Vec<Tagged>> = lists
            .iter()
            .map(|l| l.iter().map(|x| t(x.0 as i32, "")).collect())
            .collect();
        let got = merge_all(tagged);
        let got_keys: Vec<i32> = got.iter().map(|x| x.key).collect();
        let exp_keys: Vec<i32> = expected.iter().map(|x| x.0 as i32).collect();
        assert_eq!(got_keys, exp_keys);

        // Check full stability using the (key, list, index) tuples themselves
        // via merge_by_key-style comparison on key only.
        let got_full = {
            let mut acc: Vec<(u32, usize, usize)> = Vec::new();
            for l in lists.clone() {
                acc = merge_by_key(acc, l, |x| x.0);
            }
            acc
        };
        assert_eq!(got_full, expected);
    }
}
```