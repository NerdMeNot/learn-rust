fn main() {
    let temps = vec![12, 15, 11, 18];
    for i in 0..temps.len() {
        let change = temps[i + 1] - temps[i];
        println!("day {}: {change:+}", i + 1);
    }
}
