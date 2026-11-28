use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    stock.insert("apples", 3);
    stock.insert("pears", 0);
    for item in ["apples", "pears", "plums"] {
        let n = stock.get(item).unwrap();
        println!("{item}: {n}");
    }
}
