use std::time::Duration;

fn main() {
    let timeout = Duration::from_millis(500);
    let mut elapsed = Duration::ZERO;
    for step in [200, 200, 200] {
        elapsed += Duration::from_millis(step);
        let left = timeout.checked_sub(elapsed).unwrap();
        println!("{left:?} left");
    }
}
