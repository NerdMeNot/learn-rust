const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

fn day_name(offset: i32) -> &'static str {
    match offset % 7 {
        n @ 0..=6 => DAYS[n as usize],
        _ => unreachable!(),
    }
}

fn main() {
    for offset in [3, 10, -1] {
        println!("{offset}: {}", day_name(offset));
    }
}
