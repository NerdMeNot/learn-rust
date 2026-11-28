```rust
//! A fixed-capacity least-recently-used (LRU) cache.
//!
//! Entries live in a slab (`Vec<Option<Node>>`) and are linked into a
//! doubly linked recency list by index. A `HashMap` maps each key to its slot.
//! `get`, `peek`, `put` and `remove` are all O(1) on average.

use std::collections::HashMap;
use std::hash::Hash;
use std::mem;

/// Sentinel index meaning "no node".
const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    /// Neighbour that is more recently used (towards `head`).
    prev: usize,
    /// Neighbour that is less recently used (towards `tail`).
    next: usize,
}

/// A least-recently-used cache holding at most `capacity` entries.
pub struct LruCache<K, V> {
    map: HashMap<K, usize>,
    nodes: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    /// Most recently used entry, or `NIL` if empty.
    head: usize,
    /// Least recently used entry, or `NIL` if empty.
    tail: usize,
    capacity: usize,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// Creates an empty cache that holds at most `capacity` entries.
    pub fn new(capacity: usize) -> Self {
        LruCache {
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
        self.map.get(key).map(|&idx| &self.node(idx).value)
    }

    /// Inserts or replaces. Replacing returns the old value and marks the key as the most
    /// recently used. Inserting a new key into a full cache first evicts the least
    /// recently used entry.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if self.capacity == 0 {
            return None;
        }

        if let Some(&idx) = self.map.get(&key) {
            let old = mem::replace(&mut self.node_mut(idx).value, value);
            self.touch(idx);
            return Some(old);
        }

        if self.map.len() >= self.capacity {
            self.evict_lru();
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

    /// Removes the key, returning its value if it was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = self.map.remove(key)?;
        self.detach(idx);
        let node = self.take_slot(idx);
        Some(node.value)
    }

    /// Number of entries currently stored.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Whether the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Maximum number of entries the cache will hold.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    // ---- internal helpers ----

    fn node(&self, idx: usize) -> &Node<K, V> {
        self.nodes[idx].as_ref().expect("LruCache: dangling index")
    }

    fn node_mut(&mut self, idx: usize) -> &mut Node<K, V> {
        self.nodes[idx].as_mut().expect("LruCache: dangling index")
    }

    /// Empties slot `idx`, returning its node and recycling the slot.
    fn take_slot(&mut self, idx: usize) -> Node<K, V> {
        let node = self.nodes[idx].take().expect("LruCache: dangling index");
        self.free.push(idx);
        node
    }

    /// Unlinks `idx` from the recency list.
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

    /// Links a detached `idx` in as the most recently used entry.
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

    /// Marks `idx` as the most recently used entry.
    fn touch(&mut self, idx: usize) {
        if self.head != idx {
            self.detach(idx);
            self.push_front(idx);
        }
    }

    /// Drops the least recently used entry, if any.
    fn evict_lru(&mut self) {
        let idx = self.tail;
        if idx == NIL {
            return;
        }
        self.detach(idx);
        let node = self.take_slot(idx);
        self.map.remove(&node.key);
    }
}

#[cfg(test)]
mod tests {
    use super::LruCache;

    #[test]
    fn basic_put_get() {
        let mut c = LruCache::new(2);
        assert!(c.is_empty());
        assert_eq!(c.put(1, "a"), None);
        assert_eq!(c.put(2, "b"), None);
        assert_eq!(c.len(), 2);
        assert_eq!(c.get(&1), Some(&"a"));
        assert_eq!(c.get(&2), Some(&"b"));
        assert_eq!(c.get(&3), None);
        assert_eq!(c.capacity(), 2);
    }

    #[test]
    fn evicts_least_recently_used() {
        let mut c = LruCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        c.get(&1); // 2 is now LRU
        c.put(3, 30);
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&1), Some(&10));
        assert_eq!(c.peek(&3), Some(&30));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn peek_does_not_promote() {
        let mut c = LruCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        assert_eq!(c.peek(&1), Some(&10)); // 1 stays LRU
        c.put(3, 30);
        assert_eq!(c.peek(&1), None);
        assert_eq!(c.peek(&2), Some(&20));
    }

    #[test]
    fn replace_returns_old_and_promotes() {
        let mut c = LruCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        assert_eq!(c.put(1, 11), Some(10)); // 2 is now LRU
        assert_eq!(c.len(), 2);
        c.put(3, 30);
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&1), Some(&11));
    }

    #[test]
    fn remove_and_reuse_slots() {
        let mut c = LruCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        assert_eq!(c.remove(&1), Some(10));
        assert_eq!(c.remove(&1), None);
        assert_eq!(c.len(), 1);
        c.put(3, 30);
        assert_eq!(c.len(), 2);
        c.put(4, 40); // evicts 2
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&3), Some(&30));
        assert_eq!(c.peek(&4), Some(&40));
        assert_eq!(c.nodes.len(), 2); // slots were recycled
    }

    #[test]
    fn remove_everything_then_refill() {
        let mut c = LruCache::new(3);
        for i in 0..3 {
            c.put(i, i);
        }
        for i in 0..3 {
            assert_eq!(c.remove(&i), Some(i));
        }
        assert!(c.is_empty());
        for i in 10..14 {
            c.put(i, i);
        }
        assert_eq!(c.len(), 3);
        assert_eq!(c.peek(&10), None);
        assert_eq!(c.get(&13), Some(&13));
    }

    #[test]
    fn capacity_zero_stores_nothing() {
        let mut c = LruCache::new(0);
        assert_eq!(c.put(1, 10), None);
        assert_eq!(c.put(1, 11), None);
        assert_eq!(c.len(), 0);
        assert!(c.is_empty());
        assert_eq!(c.get(&1), None);
        assert_eq!(c.peek(&1), None);
        assert_eq!(c.remove(&1), None);
    }

    #[test]
    fn capacity_one() {
        let mut c = LruCache::new(1);
        c.put("a", 1);
        c.put("b", 2);
        assert_eq!(c.peek(&"a"), None);
        assert_eq!(c.get(&"b"), Some(&2));
        assert_eq!(c.put("b", 3), Some(2));
        assert_eq!(c.len(), 1);
    }
}
```