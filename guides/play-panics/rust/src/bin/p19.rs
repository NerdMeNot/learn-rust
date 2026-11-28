fn main() {
    let salaries: Vec<i32> = vec![1_200_000_000, 900_000_000, 300_000_000];
    println!("{} people", salaries.len());
    let total: i32 = salaries.iter().sum();
    println!("average: {}", total / salaries.len() as i32);
}
