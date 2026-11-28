fn main() {
    let mut tally = [0; 6];
    for roll in "3 5 1 6 2".split(' ') {
        let face: usize = roll.parse().unwrap();
        tally[face] += 1;
        println!("rolled {face}");
    }
    println!("{tally:?}");
}
