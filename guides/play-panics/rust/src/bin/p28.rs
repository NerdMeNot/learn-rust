use std::cell::RefCell;
use std::collections::HashMap;

fn main() {
    let cache: RefCell<HashMap<u64, u64>> = RefCell::new(HashMap::new());
    for n in [3, 3] {
        match cache.borrow().get(&n) {
            Some(v) => println!("cached {n}: {v}"),
            None => {
                println!("computing {n}");
                cache.borrow_mut().insert(n, n * n);
            }
        }
    }
}
