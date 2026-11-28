```rust
//! Merging of already-sorted sequences.

/// Merges two sorted slices into a new sorted `Vec`.
///
/// Elements are cloned. The merge is stable: when an element in `a` and an
/// equal element in `b` compete, the one from `a` comes first.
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

/// Merges two vectors that are sorted by `key` into one vector sorted by `key`.
///
/// The merge is stable: when keys compare equal, elements from `a` come
/// before elements from `b`. The key function is called on each comparison.
pub fn merge_by_key<T, K: Ord>(a: Vec<T>, b: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut a = a.into_iter().peekable();
    let mut b = b.into_iter().peekable();

    loop {
        let take_a = match (a.peek(), b.peek()) {
            (Some(x), Some(y)) => key(x) <= key(y),
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => break,
        };
        let next = if take_a { a.next() } else { b.next() };
        out.push(next.expect("peeked element must be present"));
    }

    out
}

/// Merges any number of sorted vectors into one sorted vector.
///
/// Lists are merged pairwise in rounds, so the total cost is O(n log k) for
/// `n` total elements across `k` lists. The merge is stable with respect to
/// the order of `lists`.
pub fn merge_all<T: Ord>(mut lists: Vec<Vec<T>>) -> Vec<T> {
    while lists.len() > 1 {
        let mut next = Vec::with_capacity(lists.len().div_ceil(2));
        let mut it = lists.into_iter();

        while let Some(a) = it.next() {
            match it.next() {
                Some(b) => next.push(merge_owned(a, b)),
                None => next.push(a),
            }
        }
        lists = next;
    }

    lists.pop().unwrap_or_default()
}

/// Merges two owned sorted vectors without cloning elements.
fn merge_owned<T: Ord>(a: Vec<T>, b: Vec<T>) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut a = a.into_iter().peekable();
    let mut b = b.into_iter().peekable();

    loop {
        let take_a = match (a.peek(), b.peek()) {
            (Some(x), Some(y)) => x <= y,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => break,
        };
        let next = if take_a { a.next() } else { b.next() };
        out.push(next.expect("peeked element must be present"));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_basic() {
        assert_eq!(merge(&[1, 3, 5], &[2, 4, 6, 8]), vec![1, 2, 3, 4, 5, 6, 8]);
        assert_eq!(merge::<i32>(&[], &[]), Vec::<i32>::new());
        assert_eq!(merge(&[1, 2], &[]), vec![1, 2]);
        assert_eq!(merge(&[], &[1, 2]), vec![1, 2]);
    }

    #[test]
    fn merge_by_key_is_stable() {
        let a = vec![(1, "a1"), (2, "a2")];
        let b = vec![(1, "b1"), (3, "b3")];
        assert_eq!(
            merge_by_key(a, b, |p| p.0),
            vec![(1, "a1"), (1, "b1"), (2, "a2"), (3, "b3")]
        );
    }

    #[test]
    fn merge_all_many() {
        let lists = vec![vec![5, 6, 9], vec![], vec![1, 4, 7], vec![2], vec![3, 8]];
        assert_eq!(merge_all(lists), (1..=9).collect::<Vec<_>>());
        assert_eq!(merge_all::<i32>(vec![]), Vec::<i32>::new());
        assert_eq!(merge_all(vec![vec![1, 2]]), vec![1, 2]);
    }
}
```