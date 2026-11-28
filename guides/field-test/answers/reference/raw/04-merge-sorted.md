```rust
//! Merging sequences that are already sorted.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Merges two slices sorted in ascending order into one sorted Vec.
/// Equal elements from `a` come before equal elements from `b`.
pub fn merge<T: Ord + Clone>(a: &[T], b: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while let (Some(x), Some(y)) = (a.get(i), b.get(j)) {
        // `<`, not `<=`: on a tie the element from `a` goes first.
        if y < x {
            out.push(y.clone());
            j += 1;
        } else {
            out.push(x.clone());
            i += 1;
        }
    }
    out.extend_from_slice(a.get(i..).unwrap_or_default());
    out.extend_from_slice(b.get(j..).unwrap_or_default());
    out
}

/// Merges two Vecs sorted (ascending) by `key` into one Vec sorted by `key`.
/// Elements with equal keys keep their order, those from `a` first.
pub fn merge_by_key<T, K: Ord>(a: Vec<T>, b: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let mut a = a.into_iter().peekable();
    let mut b = b.into_iter().peekable();
    loop {
        let from_b = match (a.peek(), b.peek()) {
            (Some(x), Some(y)) => key(y) < key(x),
            (Some(_), None) => false,
            (None, Some(_)) => true,
            (None, None) => break,
        };
        out.extend(if from_b { b.next() } else { a.next() });
    }
    out
}

/// Merges any number of Vecs, each sorted in ascending order, into one sorted Vec.
/// Equal elements keep the order of the lists they came from (earlier lists first).
pub fn merge_all<T: Ord>(lists: Vec<Vec<T>>) -> Vec<T> {
    let total = lists.iter().map(Vec::len).sum();
    let mut sources: Vec<_> = lists.into_iter().map(Vec::into_iter).collect();
    // A min-heap of each list's next element. The list's index breaks ties, so equal
    // elements come out in list order; each list has at most one element in the heap,
    // so a list's own order is kept too.
    let mut heap = BinaryHeap::with_capacity(sources.len());
    for (index, source) in sources.iter_mut().enumerate() {
        if let Some(first) = source.next() {
            heap.push(Reverse((first, index)));
        }
    }
    let mut out = Vec::with_capacity(total);
    while let Some(Reverse((value, index))) = heap.pop() {
        out.push(value);
        if let Some(next) = sources.get_mut(index).and_then(Iterator::next) {
            heap.push(Reverse((next, index)));
        }
    }
    out
}
```
