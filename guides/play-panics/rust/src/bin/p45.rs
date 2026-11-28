fn main() {
    let samples: Vec<u32> = (1..=10).collect();
    let target = 20;
    let step = samples.len() / target;
    let picked: Vec<_> = samples.iter().step_by(step).collect();
    println!("{picked:?}");
}
