fn main() {
    let mut stock: u32 = 5;
    for order in [2, 2, 2] {
        stock -= order;
        println!("left: {stock}");
    }
}
