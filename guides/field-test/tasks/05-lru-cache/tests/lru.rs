use solution::LruCache;

/// Deliberately not Clone: a cache has no reason to copy its values.
#[derive(Debug, PartialEq, Eq)]
struct Blob(String);

fn blob(s: &str) -> Blob {
    Blob(s.to_owned())
}

#[test]
fn a_new_cache_is_empty() {
    let c: LruCache<u32, u32> = LruCache::new(3);
    assert!(c.is_empty());
    assert_eq!(c.len(), 0);
    assert_eq!(c.capacity(), 3);
    assert_eq!(c.peek(&1), None);
}

#[test]
fn put_then_get() {
    let mut c = LruCache::new(2);
    assert_eq!(c.put("a", 1), None);
    assert_eq!(c.get(&"a"), Some(&1));
    assert_eq!(c.len(), 1);
}

#[test]
fn get_of_a_missing_key_is_none() {
    let mut c: LruCache<&str, i32> = LruCache::new(2);
    c.put("a", 1);
    assert_eq!(c.get(&"b"), None);
}

#[test]
fn the_least_recently_used_entry_is_evicted() {
    let mut c = LruCache::new(2);
    c.put(1, "one");
    c.put(2, "two");
    c.put(3, "three");
    assert_eq!(c.peek(&1), None);
    assert_eq!(c.peek(&2), Some(&"two"));
    assert_eq!(c.peek(&3), Some(&"three"));
    assert_eq!(c.len(), 2);
}

#[test]
fn get_marks_an_entry_as_recently_used() {
    let mut c = LruCache::new(2);
    c.put(1, "one");
    c.put(2, "two");
    assert_eq!(c.get(&1), Some(&"one"));
    c.put(3, "three");
    assert_eq!(c.peek(&1), Some(&"one"));
    assert_eq!(c.peek(&2), None);
}

#[test]
fn peek_does_not_change_the_order() {
    let mut c = LruCache::new(2);
    c.put(1, "one");
    c.put(2, "two");
    assert_eq!(c.peek(&1), Some(&"one"));
    c.put(3, "three");
    assert_eq!(c.peek(&1), None);
    assert_eq!(c.peek(&2), Some(&"two"));
}

#[test]
fn putting_an_existing_key_returns_the_old_value_and_does_not_evict() {
    let mut c = LruCache::new(2);
    c.put(1, "one");
    c.put(2, "two");
    assert_eq!(c.put(1, "uno"), Some("one"));
    assert_eq!(c.len(), 2);
    assert_eq!(c.peek(&1), Some(&"uno"));
    assert_eq!(c.peek(&2), Some(&"two"));
}

#[test]
fn putting_an_existing_key_marks_it_recently_used() {
    let mut c = LruCache::new(2);
    c.put(1, "one");
    c.put(2, "two");
    c.put(1, "uno");
    c.put(3, "three");
    assert_eq!(c.peek(&2), None);
    assert_eq!(c.peek(&1), Some(&"uno"));
}

#[test]
fn remove_returns_the_value_and_frees_a_place() {
    let mut c = LruCache::new(2);
    c.put(1, "one");
    c.put(2, "two");
    assert_eq!(c.remove(&1), Some("one"));
    assert_eq!(c.len(), 1);
    c.put(3, "three");
    assert_eq!(c.peek(&2), Some(&"two"));
    assert_eq!(c.peek(&3), Some(&"three"));
}

#[test]
fn remove_of_a_missing_key_is_none() {
    let mut c: LruCache<u8, u8> = LruCache::new(2);
    assert_eq!(c.remove(&7), None);
    c.put(1, 1);
    c.remove(&1);
    assert_eq!(c.remove(&1), None);
    assert!(c.is_empty());
}

#[test]
fn capacity_zero_stores_nothing() {
    let mut c = LruCache::new(0);
    assert_eq!(c.put("a", 1), None);
    assert_eq!(c.put("a", 2), None);
    assert!(c.is_empty());
    assert_eq!(c.get(&"a"), None);
    assert_eq!(c.capacity(), 0);
}

#[test]
fn capacity_one_keeps_the_last_put() {
    let mut c = LruCache::new(1);
    c.put("a", 1);
    c.put("b", 2);
    assert_eq!(c.peek(&"a"), None);
    assert_eq!(c.get(&"b"), Some(&2));
    assert_eq!(c.len(), 1);
}

#[test]
fn values_do_not_need_to_be_clone() {
    let mut c = LruCache::new(2);
    c.put(1, blob("one"));
    c.put(2, blob("two"));
    assert_eq!(c.get(&1), Some(&blob("one")));
    assert_eq!(c.put(1, blob("uno")), Some(blob("one")));
    c.put(3, blob("three"));
    assert_eq!(c.remove(&2), None);
    assert_eq!(c.remove(&3), Some(blob("three")));
}

#[test]
fn string_keys() {
    let mut c = LruCache::new(2);
    c.put(String::from("café"), 1);
    c.put(String::from("thé"), 2);
    assert_eq!(c.get(&String::from("café")), Some(&1));
}

/// A deliberately simple model: a Vec ordered from least to most recently used.
struct Model {
    capacity: usize,
    items: Vec<(u32, u32)>,
}

impl Model {
    fn touch(&mut self, key: u32) -> Option<u32> {
        let i = self.items.iter().position(|(k, _)| *k == key)?;
        let item = self.items.remove(i);
        self.items.push(item);
        Some(item.1)
    }
    fn put(&mut self, key: u32, value: u32) -> Option<u32> {
        if self.capacity == 0 {
            return None;
        }
        if let Some(i) = self.items.iter().position(|(k, _)| *k == key) {
            let (_, old) = self.items.remove(i);
            self.items.push((key, value));
            return Some(old);
        }
        if self.items.len() == self.capacity {
            self.items.remove(0);
        }
        self.items.push((key, value));
        None
    }
    fn remove(&mut self, key: u32) -> Option<u32> {
        let i = self.items.iter().position(|(k, _)| *k == key)?;
        Some(self.items.remove(i).1)
    }
}

#[test]
fn matches_a_simple_model_over_many_operations() {
    for capacity in [1, 2, 7, 16] {
        let mut cache = LruCache::new(capacity);
        let mut model = Model {
            capacity,
            items: Vec::new(),
        };
        // A fixed pseudo-random sequence (a linear congruential generator), so every run is the same.
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        for step in 0..5_000u32 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let key = u32::try_from((seed >> 33) % 24).unwrap();
            match (seed >> 60) % 4 {
                0 | 1 => assert_eq!(
                    cache.put(key, step),
                    model.put(key, step),
                    "put {key} at step {step}"
                ),
                2 => assert_eq!(
                    cache.get(&key).copied(),
                    model.touch(key),
                    "get {key} at step {step}"
                ),
                _ => assert_eq!(
                    cache.remove(&key),
                    model.remove(key),
                    "remove {key} at step {step}"
                ),
            }
            assert_eq!(cache.len(), model.items.len(), "len at step {step}");
            assert!(cache.len() <= capacity);
        }
    }
}
