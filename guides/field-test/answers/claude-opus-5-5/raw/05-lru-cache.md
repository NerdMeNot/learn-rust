```rust
//! A fixed-capacity least-recently-used (LRU) cache.
//!
//! Entries are stored in a slab (`Vec`) and linked into a doubly linked list
//! by index, ordered from most recently used (head) to least recently used
//! (tail). A `HashMap` maps each key to its slot in the slab, so every
//! operation runs in expected O(1) time.

use std::collections::HashMap;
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

/// A least-recently-used cache holding at most `capacity` entries.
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
    ///
    /// A cache with capacity 0 stores nothing.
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
        let i = *self.map.get(key)?;
        self.move_to_front(i);
        Some(&self.node(i).value)
    }

    /// Returns the value without changing which key is most recently used.
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key).map(|&i| &self.node(i).value)
    }

    /// Inserts or replaces. Replacing returns the old value and marks the key as the most
    /// recently used. Inserting a new key into a full cache first evicts the least
    /// recently used entry.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if self.capacity == 0 {
            return None;
        }

        if let Some(&i) = self.map.get(&key) {
            let old = mem::replace(&mut self.node_mut(i).value, value);
            self.move_to_front(i);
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
        let i = match self.free.pop() {
            Some(i) => {
                self.nodes[i] = Some(node);
                i
            }
            None => {
                self.nodes.push(Some(node));
                self.nodes.len() - 1
            }
        };
        self.map.insert(key, i);
        self.push_front(i);
        None
    }

    /// Removes the entry for `key`, returning its value if it was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let i = self.map.remove(key)?;
        Some(self.take_slot(i).value)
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

    fn node(&self, i: usize) -> &Node<K, V> {
        self.nodes[i].as_ref().expect("LruCache: linked slot is empty")
    }

    fn node_mut(&mut self, i: usize) -> &mut Node<K, V> {
        self.nodes[i].as_mut().expect("LruCache: linked slot is empty")
    }

    /// Unlinks node `i` from the list, leaving its slot occupied.
    fn detach(&mut self, i: usize) {
        let (prev, next) = {
            let n = self.node(i);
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
        let n = self.node_mut(i);
        n.prev = NIL;
        n.next = NIL;
    }

    /// Links an already-detached node `i` at the head (most recently used).
    fn push_front(&mut self, i: usize) {
        let old_head = self.head;
        {
            let n = self.node_mut(i);
            n.prev = NIL;
            n.next = old_head;
        }
        if old_head != NIL {
            self.node_mut(old_head).prev = i;
        } else {
            self.tail = i;
        }
        self.head = i;
    }

    fn move_to_front(&mut self, i: usize) {
        if self.head != i {
            self.detach(i);
            self.push_front(i);
        }
    }

    /// Unlinks node `i`, empties its slot, and returns the slot to the free list.
    fn take_slot(&mut self, i: usize) -> Node<K, V> {
        self.detach(i);
        let node = self.nodes[i].take().expect("LruCache: linked slot is empty");
        self.free.push(i);
        node
    }

    fn evict_lru(&mut self) {
        let t = self.tail;
        if t == NIL {
            return;
        }
        let node = self.take_slot(t);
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
    }

    #[test]
    fn evicts_least_recently_used() {
        let mut c = LruCache::new(2);
        c.put(1, 10);
        c.put(2, 20);
        c.get(&1); // 2 is now LRU
        assert_eq!(c.put(3, 30), None);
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
        assert_eq!(c.peek(&1), Some(&10)); // 1 remains LRU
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
        assert_eq!(c.remove(&3), Some(30));
        assert_eq!(c.remove(&4), Some(40));
        assert!(c.is_empty());
        c.put(5, 50);
        assert_eq!(c.get(&5), Some(&50));
    }

    #[test]
    fn zero_capacity_stores_nothing() {
        let mut c = LruCache::new(0);
        assert_eq!(c.put(1, 10), None);
        assert_eq!(c.put(1, 11), None);
        assert_eq!(c.len(), 0);
        assert!(c.is_empty());
        assert_eq!(c.get(&1), None);
        assert_eq!(c.capacity(), 0);
    }

    #[test]
    fn capacity_one() {
        let mut c = LruCache::new(1);
        c.put("x", 1);
        c.put("y", 2);
        assert_eq!(c.peek(&"x"), None);
        assert_eq!(c.get(&"y"), Some(&2));
        assert_eq!(c.put("y", 3), Some(2));
        assert_eq!(c.len(), 1);
    }
}
```