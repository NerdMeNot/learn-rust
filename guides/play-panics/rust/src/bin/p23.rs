fn main() {
    let tasks = [("write", true), ("review", false)];
    for tag in ["write", "ship"] {
        let total = tasks.iter().filter(|t| t.0 == tag).count();
        let done = tasks.iter().filter(|t| t.0 == tag && t.1).count();
        println!("{tag}: {}% done", done * 100 / total);
    }
}
