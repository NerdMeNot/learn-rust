```rust
//! A fixed-capacity least-recently-used (LRU) cache.
//!
//! Entries live in a slab (`Vec`) and are linked into an intrusive doubly
//! linked list by index, ordered from most recently used (head) to least
//! recently used (tail). A `HashMap` maps each key to its slot index. All
//! operations are O(1) on average.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::mem;

/// Sentinel index meaning "no node".
const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    prev: usize,
    next: usize,
}

/// A cache holding at most `capacity` entries. When full, inserting a new
/// key evicts the least recently used entry.
///
/// A cache with capacity `0` never stores anything: `put` drops the value and
/// returns `None`.
pub struct LruCache<K, V> {
    map: HashMap<K, usize>,
    slots: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    /// Most recently used.
    head: usize,
    /// Least recently used.
    tail: usize,
    capacity: usize,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// Creates an empty cache that holds at most `capacity` entries.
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

    /// Returns a reference to the value for `key` and marks it as the most
    /// recently used entry.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = *self.map.get(key)?;
        self.touch(idx);
        Some(&self.node(idx).value)
    }

    /// Like `get`, but does not count as a use.
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key).map(|&idx| &self.node(idx).value)
    }

    /// Inserts `value` under `key`, marking it as the most recently used.
    ///
    /// If the key was already present, its value is replaced and the old
    /// value is returned. Otherwise returns `None`; if the cache was full,
    /// the least recently used entry is evicted (and dropped) to make room.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if let Some(&idx) = self.map.get(&key) {
            self.touch(idx);
            return Some(mem::replace(&mut self.node_mut(idx).value, value));
        }

        if self.capacity == 0 {
            return None;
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
            Some(i) => {
                self.slots[i] = Some(node);
                i
            }
            None => {
                self.slots.push(Some(node));
                self.slots.len() - 1
            }
        };
        self.attach_front(idx);
        self.map.insert(key, idx);
        None
    }

    /// Removes `key` from the cache, returning its value if it was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = self.map.remove(key)?;
        Some(self.release(idx).value)
    }

    /// Number of entries currently in the cache.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns `true` if the cache holds no entries.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Maximum number of entries the cache can hold.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    // --- internals -------------------------------------------------------

    fn node(&self, idx: usize) -> &Node<K, V> {
        self.slots[idx].as_ref().expect("LruCache: dangling slot index")
    }

    fn node_mut(&mut self, idx: usize) -> &mut Node<K, V> {
        self.slots[idx].as_mut().expect("LruCache: dangling slot index")
    }

    /// Moves `idx` to the front (most recently used).
    fn touch(&mut self, idx: usize) {
        if self.head != idx {
            self.detach(idx);
            self.attach_front(idx);
        }
    }

    /// Unlinks `idx` from the list without freeing its slot.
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
    }

    /// Links `idx` in at the head of the list.
    fn attach_front(&mut self, idx: usize) {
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

    /// Unlinks `idx`, frees its slot, and returns the node.
    /// The caller is responsible for the map entry.
    fn release(&mut self, idx: usize) -> Node<K, V> {
        self.detach(idx);
        let node = self.slots[idx]
            .take()
            .expect("LruCache: dangling slot index");
        self.free.push(idx);
        node
    }

    /// Evicts the least recently used entry, if any.
    fn evict_lru(&mut self) {
        let idx = self.tail;
        if idx != NIL {
            let node = self.release(idx);
            self.map.remove(&node.key);
        }
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for LruCache<K, V> {
    /// Lists entries from most to least recently used.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = f.debug_map();
        let mut idx = self.head;
        while idx != NIL {
            let n = self.slots[idx].as_ref().expect("LruCache: dangling slot index");
            list.entry(&n.key, &n.value);
            idx = n.next;
        }
        list.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_least_recently_used() {
        let mut c = LruCache::new(2);
        assert_eq!(c.put(1, "a"), None);
        assert_eq!(c.put(2, "b"), None);
        assert_eq!(c.put(3, "c"), None); // evicts 1
        assert_eq!(c.peek(&1), None);
        assert_eq!(c.peek(&2), Some(&"b"));
        assert_eq!(c.peek(&3), Some(&"c"));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn get_refreshes_recency() {
        let mut c = LruCache::new(2);
        c.put(1, "a");
        c.put(2, "b");
        assert_eq!(c.get(&1), Some(&"a")); // 2 is now LRU
        c.put(3, "c");
        assert_eq!(c.peek(&2), None);
        assert_eq!(c.peek(&1), Some(&"a"));
    }

    #[test]
    fn peek_does_not_refresh_recency() {
        let mut c = LruCache::new(2);
        c.put(1, "a");
        c.put(2, "b");
        assert_eq!(c.peek(&1), Some(&"a")); // 1 stays LRU
        c.put(3, "c");
        assert_eq!(c.peek(&1), None);
        assert_eq!(c.peek(&2), Some(&"b"));
    }

    #[test]
    fn put_existing_replaces_and_refreshes() {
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
    fn remove_and_slot_reuse() {
        let mut c = LruCache::new(3);
        c.put(1, 10);
        c.put(2, 20);
        c.put(3, 30);
        assert_eq!(c.remove(&2), Some(20));
        assert_eq!(c.remove(&2), None);
        assert_eq!(c.len(), 2);
        c.put(4, 40); // fills freed slot, no eviction
        assert_eq!(c.len(), 3);
        assert_eq!(c.peek(&1), Some(&10));
        c.put(5, 50); // evicts 1
        assert_eq!(c.peek(&1), None);
        assert_eq!(c.peek(&3), Some(&30));
        assert_eq!(c.slots.len(), 3);
    }

    #[test]
    fn remove_head_and_tail() {
        let mut c = LruCache::new(3);
        c.put(1, 1);
        c.put(2, 2);
        c.put(3, 3);
        assert_eq!(c.remove(&3), Some(3)); // head
        assert_eq!(c.remove(&1), Some(1)); // tail
        assert_eq!(c.remove(&2), Some(2)); // only
        assert!(c.is_empty());
        c.put(9, 9);
        assert_eq!(c.get(&9), Some(&9));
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
    fn capacity_zero_stores_nothing() {
        let mut c = LruCache::new(0);
        assert_eq!(c.put(1, 1), None);
        assert!(c.is_empty());
        assert_eq!(c.get(&1), None);
        assert_eq!(c.capacity(), 0);
    }

    #[test]
    fn debug_lists_mru_first() {
        let mut c = LruCache::new(3);
        c.put(1, 'a');
        c.put(2, 'b');
        c.put(3, 'c');
        c.get(&1);
        assert_eq!(format!("{c:?}"), "{1: 'a', 3: 'c', 2: 'b'}");
    }
}
```

Design notes:

- **Structure:** entries sit in a `Vec`-backed slab and form a doubly linked list by index, with a `HashMap<K, usize>` alongside. Every operation is O(1) on average, and there's no `unsafe` or `Rc<RefCell>`. That's also why `K: Clone` is needed: the key is stored in both the map and the node, so eviction can remove it from the map.
- **`put` semantics:** it returns the *previous value for the same key*. Entries evicted to make room are dropped, not returned.
- **Capacity 0:** allowed. The cache never stores anything, and `put` returns `None`. If you'd rather reject it, add an `assert!(capacity > 0)` in `new`, or switch to `NonZeroUsize`.
- **No up-front allocation:** `new` doesn't preallocate, so `LruCache::new(usize::MAX)` won't try to allocate a huge buffer.