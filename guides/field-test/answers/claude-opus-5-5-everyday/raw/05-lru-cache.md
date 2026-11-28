```rust
//! A fixed-capacity least-recently-used (LRU) cache.
//!
//! Entries live in a slab (`Vec`) and are linked into an intrusive
//! doubly linked list by index, ordered from most recently used (head)
//! to least recently used (tail). A `HashMap` maps each key to its slot,
//! so `get`, `peek`, `put` and `remove` all run in expected O(1) time.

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
/// When a new key is inserted into a full cache, the least recently used
/// entry is evicted. Both [`get`](LruCache::get) and
/// [`put`](LruCache::put) count as a use; [`peek`](LruCache::peek) does not.
///
/// A cache with capacity `0` never stores anything.
pub struct LruCache<K, V> {
    map: HashMap<K, usize>,
    nodes: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    head: usize,
    tail: usize,
    capacity: usize,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// Creates an empty cache that holds at most `capacity` entries.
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

    /// Returns a reference to the value for `key`, marking it as most
    /// recently used.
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

    /// Inserts `value` under `key`, marking it as most recently used.
    ///
    /// If `key` was already present, its value is replaced and the old
    /// value is returned. Otherwise returns `None`; if the cache was full,
    /// the least recently used entry is evicted (and dropped) to make room.
    ///
    /// With a capacity of `0`, nothing is stored and `None` is returned.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if let Some(&idx) = self.map.get(&key) {
            let old = std::mem::replace(&mut self.node_mut(idx).value, value);
            self.touch(idx);
            return Some(old);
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
            Some(idx) => {
                self.nodes[idx] = Some(node);
                idx
            }
            None => {
                self.nodes.push(Some(node));
                self.nodes.len() - 1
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
        Some(self.release(idx).value)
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

    // ---- internal helpers ----

    fn node(&self, idx: usize) -> &Node<K, V> {
        self.nodes[idx].as_ref().expect("LruCache: dangling index")
    }

    fn node_mut(&mut self, idx: usize) -> &mut Node<K, V> {
        self.nodes[idx].as_mut().expect("LruCache: dangling index")
    }

    /// Moves an already-linked node to the front of the list.
    fn touch(&mut self, idx: usize) {
        if self.head != idx {
            self.detach(idx);
            self.push_front(idx);
        }
    }

    /// Unlinks a node from the list, leaving its slot occupied.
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

    /// Links an unlinked node in at the front (most recently used).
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

    /// Takes a node out of its slot and puts the slot on the free list.
    fn release(&mut self, idx: usize) -> Node<K, V> {
        let node = self.nodes[idx].take().expect("LruCache: dangling index");
        self.free.push(idx);
        node
    }

    /// Removes the least recently used entry, if any.
    fn evict_lru(&mut self) {
        let idx = self.tail;
        if idx == NIL {
            return;
        }
        self.detach(idx);
        let node = self.release(idx);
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
        assert_eq!(c.put("a", 1), None);
        assert_eq!(c.put("b", 2), None);
        assert_eq!(c.len(), 2);
        assert_eq!(c.capacity(), 2);
        assert_eq!(c.get(&"a"), Some(&1));
        assert_eq!(c.get(&"b"), Some(&2));
        assert_eq!(c.get(&"c"), None);
    }

    #[test]
    fn evicts_least_recently_used() {
        let mut c = LruCache::new(2);
        c.put("a", 1);
        c.put("b", 2);
        c.put("c", 3); // evicts "a"
        assert_eq!(c.peek(&"a"), None);
        assert_eq!(c.peek(&"b"), Some(&2));
        assert_eq!(c.peek(&"c"), Some(&3));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn get_refreshes_recency() {
        let mut c = LruCache::new(2);
        c.put("a", 1);
        c.put("b", 2);
        assert_eq!(c.get(&"a"), Some(&1));
        c.put("c", 3); // evicts "b"
        assert_eq!(c.peek(&"a"), Some(&1));
        assert_eq!(c.peek(&"b"), None);
    }

    #[test]
    fn peek_does_not_refresh_recency() {
        let mut c = LruCache::new(2);
        c.put("a", 1);
        c.put("b", 2);
        assert_eq!(c.peek(&"a"), Some(&1));
        c.put("c", 3); // still evicts "a"
        assert_eq!(c.peek(&"a"), None);
        assert_eq!(c.peek(&"b"), Some(&2));
    }

    #[test]
    fn put_existing_replaces_and_refreshes() {
        let mut c = LruCache::new(2);
        c.put("a", 1);
        c.put("b", 2);
        assert_eq!(c.put("a", 10), Some(1));
        assert_eq!(c.len(), 2);
        c.put("c", 3); // evicts "b"
        assert_eq!(c.peek(&"a"), Some(&10));
        assert_eq!(c.peek(&"b"), None);
    }

    #[test]
    fn remove_entries() {
        let mut c = LruCache::new(3);
        c.put(1, "x");
        c.put(2, "y");
        c.put(3, "z");
        assert_eq!(c.remove(&2), Some("y"));
        assert_eq!(c.remove(&2), None);
        assert_eq!(c.len(), 2);
        // Removing head and tail keeps the list consistent.
        assert_eq!(c.remove(&3), Some("z"));
        assert_eq!(c.remove(&1), Some("x"));
        assert!(c.is_empty());
        c.put(4, "w");
        assert_eq!(c.get(&4), Some(&"w"));
    }

    #[test]
    fn slots_are_reused() {
        let mut c = LruCache::new(2);
        for i in 0..1000 {
            c.put(i, i * 2);
        }
        assert_eq!(c.len(), 2);
        assert!(c.nodes.len() <= 2);
        assert_eq!(c.peek(&998), Some(&1996));
        assert_eq!(c.peek(&999), Some(&1998));
    }

    #[test]
    fn zero_capacity_stores_nothing() {
        let mut c = LruCache::new(0);
        assert_eq!(c.put("a", 1), None);
        assert_eq!(c.get(&"a"), None);
        assert!(c.is_empty());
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

    #[test]
    fn works_with_owned_keys() {
        let mut c: LruCache<String, Vec<u8>> = LruCache::new(2);
        c.put("one".to_string(), vec![1]);
        c.put("two".to_string(), vec![2]);
        assert_eq!(c.get(&"one".to_string()), Some(&vec![1]));
        c.put("three".to_string(), vec![3]);
        assert_eq!(c.peek(&"two".to_string()), None);
    }
}
```