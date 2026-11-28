fn main() {
    let config = "name=demo\nport=8080\ndebug\n";
    for line in config.lines() {
        let (key, value) = line.split_once('=').unwrap();
        println!("{key} -> {value}");
    }
}
