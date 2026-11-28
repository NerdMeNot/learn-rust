use std::cell::RefCell;

fn transfer(from: &RefCell<i64>, to: &RefCell<i64>, amount: i64) {
    let mut a = from.borrow_mut();
    let mut b = to.borrow_mut();
    *a -= amount;
    *b += amount;
}

fn main() {
    let (alice, bob) = (RefCell::new(100), RefCell::new(50));
    transfer(&alice, &bob, 30);
    println!("alice {}, bob {}", alice.borrow(), bob.borrow());
    transfer(&alice, &alice, 10);
    println!("alice {}", alice.borrow());
}
