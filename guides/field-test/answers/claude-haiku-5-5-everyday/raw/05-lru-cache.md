```rust
//! A fixed-capacity least-recently-used (LRU) cache.
//!
//! Entries live in a slab of nodes linked into a doubly-linked recency list,
//! with a `HashMap` from keys to slab indices. All operations are O(1) on
//! average.

use std::collections::HashMap;
use std::hash::Hash;

/// Sentinel index meaning "no node".
const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    /// Index of the more recently used neighbor (towards the head).
    prev: usize,
    /// Index of the less recently used neighbor (towards the tail).
    next: usize,
}

/// A cache holding at most `capacity` entries. When full, inserting a new
/// key evicts the least recently used entry.
pub struct LruCache<K, V> {
    map: HashMap<K, usize>,
    /// Slab of nodes. Freed slots are `None` and tracked in `free`.
    nodes: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    /// Most recently used node, or `NIL` if empty.
    head: usize,
    /// Least recently used node, or `NIL` if empty.
    tail: usize,
    capacity: usize,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// Creates an empty cache that holds at most `capacity` entries.
    ///
    /// # Panics
    ///
    /// Panics if `capacity` is zero.
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "LruCache capacity must be greater than zero");
        LruCache {
            map: HashMap::new(),
            nodes: Vec::new(),
            free: Vec::new(),
            head: NIL,
            tail: NIL,
            capacity,
        }
    }

    /// Returns a reference to the value for `key` and marks it as the most
    /// recently used entry.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.detach(idx);
        self.push_front(idx);
        Some(&self.node(idx).value)
    }

    /// Like `get`, but does not count as a use.
    pub fn peek(&self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        Some(&self.node(idx).value)
    }

    /// Inserts `key` with `value` and marks it as the most recently used
    /// entry.
    ///
    /// If `key` was already present, its value is replaced and the old value
    /// is returned. If the key is new and the cache is full, the least
    /// recently used entry is evicted to make room; the evicted entry is
    /// dropped and not returned.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if let Some(idx) = self.map.get(&key).copied() {
            self.detach(idx);
            self.push_front(idx);
            let old = std::mem::replace(&mut self.node_mut(idx).value, value);
            return Some(old);
        }

        if self.len() == self.capacity {
            self.evict_tail();
        }

        let idx = self.alloc(Node {
            key: key.clone(),
            value,
            prev: NIL,
            next: NIL,
        });
        self.map.insert(key, idx);
        self.push_front(idx);
        None
    }

    /// Removes `key` from the cache and returns its value, if present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = self.map.remove(key)?;
        self.detach(idx);
        let node = self.nodes[idx].take().expect("live node");
        self.free.push(idx);
        Some(node.value)
    }

    /// Returns the number of entries currently in the cache.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns `true` if the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns the maximum number of entries the cache can hold.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    // ---- internal helpers ----

    fn node(&self, idx: usize) -> &Node<K, V> {
        self.nodes[idx].as_ref().expect("live node")
    }

    fn node_mut(&mut self, idx: usize) -> &mut Node<K, V> {
        self.nodes[idx].as_mut().expect("live node")
    }

    /// Stores `node` in a free slot (or a new one) and returns its index.
    fn alloc(&mut self, node: Node<K, V>) -> usize {
        if let Some(idx) = self.free.pop() {
            self.nodes[idx] = Some(node);
            idx
        } else {
            self.nodes.push(Some(node));
            self.nodes.len() - 1
        }
    }

    /// Unlinks node `idx` from the recency list. Its `prev`/`next` are reset.
    fn detach(&mut self, idx: usize) {
        let (prev, next) = {
            let n = self.node(idx);
            (n.prev, n.next)
        };

        if prev != NIL {
            self.node_mut(prev).next = next;
        } else {
            self.head = next;
        }

        if next != NIL {
            self.node_mut(next).prev = prev;
        } else {
            self.tail = prev;
        }

        let n = self.node_mut(idx);
        n.prev = NIL;
        n.next = NIL;
    }

    /// Links the detached node `idx` at the head (most recently used) of the
    /// recency list.
    fn push_front(&mut self, idx: usize) {
        let old_head = self.head;
        {
            let n = self.node_mut(idx);
            n.prev = NIL;
            n.next = old_head;
        }

        if old_head != NIL {
            self.node_mut(old_head).prev = idx;
        } else {
            self.tail = idx;
        }
        self.head = idx;
    }

    /// Removes the least recently used entry.
    fn evict_tail(&mut self) {
        let idx = self.tail;
        if idx == NIL {
            return;
        }
        self.detach(idx);
        let node = self.nodes[idx].take().expect("live node");
        self.map.remove(&node.key);
        self.free.push(idx);
    }
}

#[cfg(test)]
mod tests {
    use super::LruCache;

    #[test]
    fn basic_put_get() {
        let mut c = LruCache::new(2);
        assert!(c.is_empty());
        assert_eq!(c.capacity(), 2);
        assert_eq!(c.put("a", 1), None);
        assert_eq!(c.put("b", 2), None);
        assert_eq!(c.len(), 2);
        assert_eq!(c.get(&"a"), Some(&1));
        assert_eq!(c.get(&"z"), None);
    }

    #[test]
    fn evicts_least_recently_used() {
        let mut c = LruCache::new(2);
        c.put(1, "one");
        c.put(2, "two");
        c.get(&1); // 2 is now LRU
        c.put(3, "three");
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&1), Some(&"one"));
        assert_eq!(c.peek(&3), Some(&"three"));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn peek_does_not_refresh() {
        let mut c = LruCache::new(2);
        c.put(1, 'a');
        c.put(2, 'b');
        c.peek(&1); // does not count as use; 1 stays LRU
        c.put(3, 'c');
        assert_eq!(c.peek(&1), None);
        assert_eq!(c.peek(&2), Some(&'b'));
    }

    #[test]
    fn put_existing_replaces_and_refreshes() {
        let mut c = LruCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        assert_eq!(c.put(1, 11), Some(10));
        assert_eq!(c.len(), 2);
        c.put(3, 30); // evicts 2, since 1 was refreshed
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&1), Some(&11));
    }

    #[test]
    fn remove_and_reuse_slots() {
        let mut c = LruCache::new(2);
        c.put(1, 1);
        c.put(2, 2);
        assert_eq!(c.remove(&1), Some(1));
        assert_eq!(c.remove(&1), None);
        assert_eq!(c.len(), 1);
        c.put(3, 3);
        c.put(4, 4); // evicts 2
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&3), Some(&3));
        assert_eq!(c.peek(&4), Some(&4));
        assert_eq!(c.remove(&4), Some(4));
        assert_eq!(c.remove(&3), Some(3));
        assert!(c.is_empty());
        c.put(5, 5);
        assert_eq!(c.peek(&5), Some(&5));
    }

    #[test]
    fn capacity_one() {
        let mut c = LruCache::new(1);
        c.put("x", 1);
        c.put("y", 2);
        assert_eq!(c.peek(&"x"), None);
        assert_eq!(c.get(&"y"), Some(&2));
        assert_eq!(c.len(), 1);
    }

    #[test]
    #[should_panic]
    fn zero_capacity_panics() {
        let _ = LruCache::<u32, u32>::new(0);
    }
}
```

I haven't compiled or run this, since I only have the file contents here. The design choices you didn't specify:

- **Capacity 0 panics** in `new`, because a cache that can't hold anything has no sensible `put` behavior.
- **Eviction on `put` returns nothing.** The evicted value is dropped, and `put` returns `Option<V>` only for a replaced value, matching your signature.
- **Keys are cloned** once into the internal map. This is why the `Clone` bound is needed.