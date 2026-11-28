```rust
//! Merge utilities for sequences that are already sorted.

/// Merges two slices sorted in ascending order into one sorted Vec.
/// Equal elements from `a` come before equal elements from `b`.
pub fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);

    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            out.push(a[i].clone());
            i += 1;
        } else {
            out.push(b[j].clone());
            j += 1;
        }
    }

    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

/// Merges two Vecs sorted (ascending) by `key` into one Vec sorted by `key`.
/// Elements with equal keys keep their order, those from `a` first.
pub fn merge_by_key<T, K: Ord>(a: Vec<T>, b: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    merge_with(a, b, |x, y| key(x) <= key(y))
}

/// Merges any number of Vecs, each sorted in ascending order, into one sorted Vec.
/// Equal elements keep the order of the lists they came from (earlier lists first).
pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T> {
    let mut lists = lists;

    // Repeatedly merge adjacent pairs. Pairing neighbours (never reordering
    // them) keeps earlier lists ahead of later ones for equal elements.
    while lists.len() > 1 {
        let mut next = Vec::with_capacity(lists.len().div_ceil(2));
        let mut it = lists.into_iter();
        while let Some(a) = it.next() {
            match it.next() {
                Some(b) => next.push(merge_with(a, b, |x, y| x <= y)),
                None => next.push(a),
            }
        }
        lists = next;
    }

    lists.pop().unwrap_or_default()
}

/// Core stable merge. `a_first(x, y)` returns true when the element `x` from
/// `a` should be emitted before the element `y` from `b`; it must return true
/// for ties to keep `a`'s elements first.
fn merge_with<T>(a: Vec<T>, b: Vec<T>, a_first: impl Fn(&T, &T) -> bool) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut a = a.into_iter().peekable();
    let mut b = b.into_iter().peekable();

    loop {
        let take_a = match (a.peek(), b.peek()) {
            (Some(x), Some(y)) => a_first(x, y),
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => break,
        };
        let next = if take_a { a.next() } else { b.next() };
        out.extend(next);
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_basic() {
        assert_eq!(merge(&[1, 3, 5], &[2, 4, 6, 7]), vec![1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(merge::<i32>(&[], &[]), Vec::<i32>::new());
        assert_eq!(merge(&[1, 2], &[]), vec![1, 2]);
    }

    #[test]
    fn merge_by_key_is_stable() {
        let a = vec![(1, "a1"), (2, "a2")];
        let b = vec![(1, "b1"), (3, "b3")];
        let out = merge_by_key(a, b, |p| p.0);
        assert_eq!(out, vec![(1, "a1"), (1, "b1"), (2, "a2"), (3, "b3")]);
    }

    #[test]
    fn merge_all_is_stable_and_handles_edges() {
        assert_eq!(merge_all::<i32>(vec![]), Vec::<i32>::new());
        assert_eq!(merge_all(vec![vec![3, 9]]), vec![3, 9]);
        assert_eq!(
            merge_all(vec![vec![1, 4], vec![2, 4], vec![], vec![0, 4, 5]]),
            vec![0, 1, 2, 4, 4, 4, 5]
        );

        let out = merge_all(vec![
            vec![(1, 'a')],
            vec![(1, 'b')],
            vec![(1, 'c')],
        ]);
        assert_eq!(out, vec![(1, 'a'), (1, 'b'), (1, 'c')]);
    }
}
```

I haven't compiled or run this, so the tests are unverified. The one design choice I made beyond the spec is `merge_all` merging adjacent pairs in rounds, which keeps earlier lists ahead of later ones for equal elements.