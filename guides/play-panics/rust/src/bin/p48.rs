use std::num::NonZero;

fn main() {
    for setting in ["4", "0"] {
        let n: usize = setting.parse().unwrap();
        let workers = NonZero::new(n).unwrap();
        println!("using {workers} workers");
    }
}
