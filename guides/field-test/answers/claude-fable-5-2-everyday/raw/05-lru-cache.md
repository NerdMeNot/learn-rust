```rust
//! A fixed-capacity least-recently-used (LRU) cache.
//!
//! Entries live in a slab (`Vec`) and are threaded together as a doubly
//! linked list by index, ordered from most to least recently used. A
//! `HashMap` maps keys to slab indices, so all operations are O(1) on
//! average and the implementation needs no `unsafe`.

use std::collections::HashMap;
use std::hash::Hash;

/// Sentinel index meaning "no node".
const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    prev: usize,
    next: usize,
}

/// A least-recently-used cache holding at most `capacity` entries.
///
/// When inserting a new key into a full cache, the least recently used
/// entry is evicted. `get` and `put` count as uses; `peek` does not.
///
/// A cache with capacity 0 never stores anything.
pub struct LruCache<K, V> {
    map: HashMap<K, usize>,
    slots: Vec<Option<Node<K, V>>>,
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
    /// Memory is allocated lazily as entries are inserted.
    pub fn new(capacity: usize) -> Self {
        Self {
            map: HashMap::new(),
            slots: Vec::new(),
            free: Vec::new(),
            head: NIL,
            tail: NIL,
            capacity,
        }
    }

    /// Returns a reference to the value for `key`, marking it as the most
    /// recently used entry.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.touch(idx);
        Some(&self.node(idx).value)
    }

    /// Like `get`, but does not count as a use.
    pub fn peek(&self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        Some(&self.node(idx).value)
    }

    /// Inserts or updates `key` with `value`, marking it as the most
    /// recently used entry.
    ///
    /// Returns the previous value if the key was already present. If the
    /// key is new and the cache is full, the least recently used entry is
    /// evicted (and dropped). With capacity 0, nothing is stored and `None`
    /// is returned.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if self.capacity == 0 {
            return None;
        }

        if let Some(&idx) = self.map.get(&key) {
            let old = std::mem::replace(&mut self.node_mut(idx).value, value);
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
                self.slots[idx] = Some(node);
                idx
            }
            None => {
                self.slots.push(Some(node));
                self.slots.len() - 1
            }
        };
        self.push_front(idx);
        self.map.insert(key, idx);
        None
    }

    /// Removes `key` from the cache, returning its value if it was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = self.map.remove(key)?;
        self.detach(idx);
        let node = self.slots[idx].take().expect("mapped slot is occupied");
        self.free.push(idx);
        Some(node.value)
    }

    /// Returns the number of entries currently in the cache.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns `true` if the cache contains no entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns the maximum number of entries the cache can hold.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    // --- internals ---

    fn node(&self, idx: usize) -> &Node<K, V> {
        self.slots[idx].as_ref().expect("linked slot is occupied")
    }

    fn node_mut(&mut self, idx: usize) -> &mut Node<K, V> {
        self.slots[idx].as_mut().expect("linked slot is occupied")
    }

    /// Moves the node at `idx` to the front (most recently used).
    fn touch(&mut self, idx: usize) {
        if self.head != idx {
            self.detach(idx);
            self.push_front(idx);
        }
    }

    /// Unlinks the node at `idx` from the recency list.
    fn detach(&mut self, idx: usize) {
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
    }

    /// Links the (detached) node at `idx` at the front of the recency list.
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

    /// Removes the least recently used entry, if any.
    fn evict_lru(&mut self) {
        let idx = self.tail;
        if idx == NIL {
            return;
        }
        self.detach(idx);
        let node = self.slots[idx].take().expect("tail slot is occupied");
        self.map.remove(&node.key);
        self.free.push(idx);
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
    fn peek_does_not_count_as_use() {
        let mut c = LruCache::new(2);
        c.put("a", 1);
        c.put("b", 2);
        assert_eq!(c.peek(&"a"), Some(&1)); // "a" stays LRU
        c.put("c", 3);
        assert_eq!(c.peek(&"a"), None);
        assert_eq!(c.peek(&"b"), Some(&2));
    }

    #[test]
    fn put_existing_updates_and_refreshes() {
        let mut c = LruCache::new(2);
        c.put("a", 1);
        c.put("b", 2);
        assert_eq!(c.put("a", 10), Some(1)); // "b" is now LRU
        c.put("c", 3);
        assert_eq!(c.peek(&"b"), None);
        assert_eq!(c.peek(&"a"), Some(&10));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn remove_and_reuse() {
        let mut c = LruCache::new(2);
        c.put(1, "one");
        c.put(2, "two");
        assert_eq!(c.remove(&1), Some("one"));
        assert_eq!(c.remove(&1), None);
        assert_eq!(c.len(), 1);
        c.put(3, "three");
        c.put(4, "four"); // evicts 2
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.get(&3), Some(&"three"));
        assert_eq!(c.get(&4), Some(&"four"));
        assert_eq!(c.remove(&3), Some("three"));
        assert_eq!(c.remove(&4), Some("four"));
        assert!(c.is_empty());
    }

    #[test]
    fn zero_capacity_stores_nothing() {
        let mut c = LruCache::new(0);
        assert_eq!(c.put("a", 1), None);
        assert_eq!(c.get(&"a"), None);
        assert!(c.is_empty());
        assert_eq!(c.capacity(), 0);
    }
}
```

I haven't compiled this or run the tests here.

- **`put` return value:** it returns the previous value only when the key was already present. An entry evicted to make room is dropped, not returned.
- **Capacity 0:** `new(0)` is allowed, and `put` then drops the value and returns `None`.