fn main() {
    let mut row = Vec::new();
    for (col, value) in [(0, "id"), (1, "name"), (3, "email")] {
        row.insert(col, value);
        println!("{row:?}");
    }
}
