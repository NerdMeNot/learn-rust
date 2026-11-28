fn main() {
    let mut scores = vec![42, 17, 8];
    scores.retain(|&s| s > 50);
    println!("{} scores kept", scores.len());
    let best = scores[scores.len() - 1];
    println!("best: {best}");
}
