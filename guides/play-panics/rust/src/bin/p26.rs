fn main() {
    let word = "piñata";
    let n = word.chars().count();
    println!("{n} letters");
    println!("last three: {}", &word[n - 3..]);
}
