use std::rc::Rc;

fn main() {
    let config = Rc::new(String::from("debug=true"));
    let shared = Rc::clone(&config);
    println!("{} owners", Rc::strong_count(&config));
    let text = Rc::try_unwrap(config).unwrap();
    println!("{text} / {shared}");
}
