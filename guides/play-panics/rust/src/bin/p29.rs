use std::cell::RefCell;

fn total(items: &RefCell<Vec<u32>>) -> u32 {
    items.borrow().iter().sum()
}

fn main() {
    let items = RefCell::new(vec![3, 4]);
    let mut list = items.borrow_mut();
    list.push(5);
    println!("total: {}", total(&items));
}
