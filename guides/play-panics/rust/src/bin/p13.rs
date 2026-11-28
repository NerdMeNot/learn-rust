use std::env;

fn main() {
    println!("starting");
    let name = env::args().nth(1).expect("usage: greet <name>");
    println!("hello, {name}");
}
