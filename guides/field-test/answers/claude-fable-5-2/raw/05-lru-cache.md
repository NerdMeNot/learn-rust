```rust
//! A fixed-capacity least-recently-used (LRU) cache.
//!
//! All operations are O(1) on average. Entries live in a slab (`Vec`) and are
//! threaded into a doubly linked list by index, so no `unsafe` is needed.

use std::collections::HashMap;
use std::hash::Hash;

/// Sentinel index meaning "no node".
const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    /// Neighbour towards the most recently used end.
    prev: usize,
    /// Neighbour towards the least recently used end.
    next: usize,
}

/// A least-recently-used cache with a fixed capacity.
pub struct LruCache<K, V> {
    capacity: usize,
    /// Maps each key to the index of its node in `nodes`.
    map: HashMap<K, usize>,
    /// Slab of nodes; `None` marks a vacant slot listed in `free`.
    nodes: Vec<Option<Node<K, V>>>,
    /// Indices of vacant slots in `nodes`, available for reuse.
    free: Vec<usize>,
    /// Most recently used node, or `NIL` if empty.
    head: usize,
    /// Least recently used node, or `NIL` if empty.
    tail: usize,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// Creates an empty cache holding at most `capacity` entries.
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            map: HashMap::new(),
            nodes: Vec::new(),
            free: Vec::new(),
            head: NIL,
            tail: NIL,
        }
    }

    /// Returns the value and marks the key as the most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.move_to_front(idx);
        Some(&self.node(idx).value)
    }

    /// Returns the value without changing which key is most recently used.
    pub fn peek(&self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        Some(&self.node(idx).value)
    }

    /// Inserts or replaces. Replacing returns the old value and marks the key as the most
    /// recently used. Inserting a new key into a full cache first evicts the least
    /// recently used entry.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if self.capacity == 0 {
            return None;
        }

        if let Some(&idx) = self.map.get(&key) {
            let old = std::mem::replace(&mut self.node_mut(idx).value, value);
            self.move_to_front(idx);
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
        Some(self.release(idx).value)
    }

    /// Returns the number of entries currently stored.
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

    // ----- internal helpers -----

    fn node(&self, idx: usize) -> &Node<K, V> {
        self.nodes[idx]
            .as_ref()
            .expect("LruCache invariant: indexed slot is occupied")
    }

    fn node_mut(&mut self, idx: usize) -> &mut Node<K, V> {
        self.nodes[idx]
            .as_mut()
            .expect("LruCache invariant: indexed slot is occupied")
    }

    /// Removes the least recently used entry, if any.
    fn evict_lru(&mut self) {
        let idx = self.tail;
        if idx == NIL {
            return;
        }
        let node = self.release(idx);
        self.map.remove(&node.key);
    }

    /// Unlinks the node at `idx`, vacates its slot, and returns it.
    /// Does not touch `map`.
    fn release(&mut self, idx: usize) -> Node<K, V> {
        self.detach(idx);
        let node = self.nodes[idx]
            .take()
            .expect("LruCache invariant: indexed slot is occupied");
        self.free.push(idx);
        node
    }

    fn move_to_front(&mut self, idx: usize) {
        if self.head != idx {
            self.detach(idx);
            self.push_front(idx);
        }
    }

    /// Unlinks the node at `idx` from the recency list.
    fn detach(&mut self, idx: usize) {
        let (prev, next) = {
            let node = self.node(idx);
            (node.prev, node.next)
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

        let node = self.node_mut(idx);
        node.prev = NIL;
        node.next = NIL;
    }

    /// Links the (detached) node at `idx` in as the most recently used.
    fn push_front(&mut self, idx: usize) {
        let old_head = self.head;
        {
            let node = self.node_mut(idx);
            node.prev = NIL;
            node.next = old_head;
        }
        if old_head == NIL {
            self.tail = idx;
        } else {
            self.node_mut(old_head).prev = idx;
        }
        self.head = idx;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_least_recently_used() {
        let mut c = LruCache::new(2);
        assert_eq!(c.put("a", 1), None);
        assert_eq!(c.put("b", 2), None);
        assert_eq!(c.get(&"a"), Some(&1)); // "b" is now LRU
        assert_eq!(c.put("c", 3), None);
        assert_eq!(c.peek(&"b"), None);
        assert_eq!(c.peek(&"a"), Some(&1));
        assert_eq!(c.peek(&"c"), Some(&3));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn peek_does_not_refresh() {
        let mut c = LruCache::new(2);
        c.put(1, "one");
        c.put(2, "two");
        assert_eq!(c.peek(&1), Some(&"one"));
        c.put(3, "three"); // evicts 1, since peek did not refresh it
        assert_eq!(c.peek(&1), None);
        assert_eq!(c.peek(&2), Some(&"two"));
    }

    #[test]
    fn replace_returns_old_and_refreshes() {
        let mut c = LruCache::new(2);
        c.put(1, "a");
        c.put(2, "b");
        assert_eq!(c.put(1, "A"), Some("a")); // 2 is now LRU
        assert_eq!(c.len(), 2);
        c.put(3, "c");
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&1), Some(&"A"));
    }

    #[test]
    fn remove_and_reuse() {
        let mut c = LruCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        assert_eq!(c.remove(&1), Some(10));
        assert_eq!(c.remove(&1), None);
        assert_eq!(c.len(), 1);
        c.put(3, 30);
        c.put(4, 40); // evicts 2
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.get(&3), Some(&30));
        assert_eq!(c.get(&4), Some(&40));
        assert_eq!(c.remove(&3), Some(30));
        assert_eq!(c.remove(&4), Some(40));
        assert!(c.is_empty());
    }

    #[test]
    fn zero_capacity_stores_nothing() {
        let mut c = LruCache::new(0);
        assert_eq!(c.put(1, 1), None);
        assert_eq!(c.put(1, 2), None);
        assert_eq!(c.get(&1), None);
        assert_eq!(c.len(), 0);
        assert!(c.is_empty());
        assert_eq!(c.capacity(), 0);
    }

    #[test]
    fn capacity_one() {
        let mut c = LruCache::new(1);
        c.put("a", 1);
        c.put("b", 2);
        assert_eq!(c.get(&"a"), None);
        assert_eq!(c.get(&"b"), Some(&2));
        assert_eq!(c.len(), 1);
    }
}
```