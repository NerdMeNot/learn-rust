fn layout(names: &[&str], width: usize) {
    for row in names.chunks(width / 12) {
        println!("{}", row.join(" | "));
    }
}

fn main() {
    let names = ["ana", "ben", "cy", "dee", "eve"];
    layout(&names, 40);
    layout(&names, 10);
}
