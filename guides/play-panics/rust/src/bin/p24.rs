fn short(name: &str) -> &str {
    if name.len() > 4 { &name[..4] } else { name }
}

fn main() {
    for name in ["Sam", "Robert", "Renée"] {
        println!("{name} -> {}", short(name));
    }
}
