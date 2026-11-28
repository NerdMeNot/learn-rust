fn main() {
    let input = "n/a";
    let readings: Vec<i32> = input.split(',').filter_map(|s| s.parse().ok()).collect();
    println!("{} readings", readings.len());
    let peak = readings.iter().max().unwrap();
    println!("peak: {peak}");
}
