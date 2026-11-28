fn main() {
    let jobs = ["build", "test", "deploy"];
    let workers: Vec<&str> = Vec::new();
    for (i, job) in jobs.iter().enumerate() {
        let w = i % workers.len();
        println!("{job} -> {}", workers[w]);
    }
}
