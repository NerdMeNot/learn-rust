```rust
//! A fixed-capacity least-recently-used cache.
//!
//! Entries live in a slab of nodes linked into a doubly-linked recency list.
//! A `HashMap` maps each key to its node's slot, so `get`, `peek`, `put`, and
//! `remove` are all O(1) on average. No `unsafe` code is used.

use std::collections::HashMap;
use std::hash::Hash;

/// Sentinel index meaning "no node".
const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    /// Slot of the more recently used neighbour, or `NIL`.
    prev: usize,
    /// Slot of the less recently used neighbour, or `NIL`.
    next: usize,
}

/// A least-recently-used cache with a fixed capacity.
///
/// When a new key is inserted into a full cache, the least recently used
/// entry is evicted. Reading with [`get`](LruCache::get) or replacing with
/// [`put`](LruCache::put) marks a key as most recently used; [`peek`](LruCache::peek)
/// does not.
pub struct LruCache<K, V> {
    /// Maps each key to the slot of its node in `nodes`.
    map: HashMap<K, usize>,
    /// Slab of nodes. `None` marks a free slot.
    nodes: Vec<Option<Node<K, V>>>,
    /// Indices of free slots in `nodes`, available for reuse.
    free: Vec<usize>,
    /// Most recently used slot, or `NIL` when empty.
    head: usize,
    /// Least recently used slot, or `NIL` when empty.
    tail: usize,
    capacity: usize,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// Creates an empty cache that holds at most `capacity` entries.
    /// A capacity of 0 yields a cache that stores nothing.
    pub fn new(capacity: usize) -> Self {
        Self {
            map: HashMap::new(),
            nodes: Vec::new(),
            free: Vec::new(),
            head: NIL,
            tail: NIL,
            capacity,
        }
    }

    /// Returns the value and marks the key as the most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.touch(idx);
        Some(&self.node(idx).value)
    }

    /// Returns the value without changing which key is most recently used.
    pub fn peek(&self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        Some(&self.node(idx).value)
    }

    /// Inserts or replaces. Replacing returns the old value and marks the key as the
    /// most recently used. Inserting a new key into a full cache first evicts the least
    /// recently used entry.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if self.capacity == 0 {
            return None;
        }

        let existing = self.map.get(&key).copied();
        if let Some(idx) = existing {
            self.touch(idx);
            let node = self.node_mut(idx);
            return Some(std::mem::replace(&mut node.value, value));
        }

        if self.map.len() == self.capacity {
            let tail = self.tail;
            let evicted = self.take_slot(tail);
            let _ = self.map.remove(&evicted.key);
        }

        let node = Node {
            key: key.clone(),
            value,
            prev: NIL,
            next: NIL,
        };
        let idx = match self.free.pop() {
            Some(idx) => {
                self.nodes[idx] = Some(node);
                idx
            }
            None => {
                self.nodes.push(Some(node));
                self.nodes.len() - 1
            }
        };
        self.map.insert(key, idx);
        self.push_front(idx);
        None
    }

    /// Removes the key and returns its value, if present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = self.map.remove(key)?;
        let node = self.take_slot(idx);
        Some(node.value)
    }

    /// Returns the number of entries currently stored.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns `true` if the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns the maximum number of entries the cache holds.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    // ----- private helpers -----

    fn node(&self, idx: usize) -> &Node<K, V> {
        self.nodes[idx].as_ref().expect("slot in use")
    }

    fn node_mut(&mut self, idx: usize) -> &mut Node<K, V> {
        self.nodes[idx].as_mut().expect("slot in use")
    }

    /// Moves a node to the front (most recently used position).
    fn touch(&mut self, idx: usize) {
        if self.head == idx {
            return;
        }
        self.unlink(idx);
        self.push_front(idx);
    }

    /// Detaches a node from the recency list, leaving its neighbours linked.
    fn unlink(&mut self, idx: usize) {
        let (prev, next) = {
            let n = self.node(idx);
            (n.prev, n.next)
        };

        if prev == NIL {
            self.head = next;
        } else {
            self.node_mut(prev).next = next;
        }

        if next == NIL {
            self.tail = prev;
        } else {
            self.node_mut(next).prev = prev;
        }

        let n = self.node_mut(idx);
        n.prev = NIL;
        n.next = NIL;
    }

    /// Links a detached node at the front of the recency list.
    fn push_front(&mut self, idx: usize) {
        let old_head = self.head;
        {
            let n = self.node_mut(idx);
            n.prev = NIL;
            n.next = old_head;
        }

        if old_head == NIL {
            self.tail = idx;
        } else {
            self.node_mut(old_head).prev = idx;
        }
        self.head = idx;
    }

    /// Unlinks a node, frees its slot for reuse, and returns the node.
    /// The caller is responsible for removing the key from `map`.
    fn take_slot(&mut self, idx: usize) -> Node<K, V> {
        self.unlink(idx);
        let node = self.nodes[idx].take().expect("slot in use");
        self.free.push(idx);
        node
    }
}

#[cfg(test)]
mod tests {
    use super::LruCache;

    #[test]
    fn evicts_least_recently_used() {
        let mut c = LruCache::new(2);
        c.put(1, "a");
        c.put(2, "b");
        assert_eq!(c.get(&1), Some(&"a")); // 2 is now LRU
        c.put(3, "c");
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&1), Some(&"a"));
        assert_eq!(c.peek(&3), Some(&"c"));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn peek_does_not_touch() {
        let mut c = LruCache::new(2);
        c.put(1, "a");
        c.put(2, "b");
        assert_eq!(c.peek(&1), Some(&"a")); // 1 stays LRU
        c.put(3, "c");
        assert_eq!(c.peek(&1), None);
        assert_eq!(c.peek(&2), Some(&"b"));
    }

    #[test]
    fn replace_returns_old_and_touches() {
        let mut c = LruCache::new(2);
        assert_eq!(c.put(1, "a"), None);
        c.put(2, "b");
        assert_eq!(c.put(1, "A"), Some("a")); // 1 now MRU, 2 LRU
        c.put(3, "c");
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&1), Some(&"A"));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn remove_frees_space() {
        let mut c = LruCache::new(2);
        c.put(1, "a");
        c.put(2, "b");
        assert_eq!(c.remove(&1), Some("a"));
        assert_eq!(c.remove(&1), None);
        assert_eq!(c.len(), 1);
        c.put(3, "c");
        assert_eq!(c.peek(&2), Some(&"b"));
        assert_eq!(c.peek(&3), Some(&"c"));
    }

    #[test]
    fn capacity_zero_stores_nothing() {
        let mut c = LruCache::new(0);
        assert_eq!(c.put(1, "a"), None);
        assert_eq!(c.peek(&1), None);
        assert!(c.is_empty());
        assert_eq!(c.capacity(), 0);
    }

    #[test]
    fn single_slot_cache() {
        let mut c = LruCache::new(1);
        c.put(1, 10);
        c.put(2, 20);
        assert_eq!(c.peek(&1), None);
        assert_eq!(c.get(&2), Some(&20));
        assert_eq!(c.remove(&2), Some(20));
        assert!(c.is_empty());
        c.put(3, 30);
        assert_eq!(c.peek(&3), Some(&30));
    }
}
```

This is written with std only and no `unsafe`. I haven't compiled or run it, so the first check should be `cargo test`.