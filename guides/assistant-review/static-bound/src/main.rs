struct Request {
    user: &'static str,
    path: String,
}

fn parse(line: &'static str) -> Request {
    let (user, path) = line.split_once(' ').unwrap_or(("anonymous", line));
    Request { user, path: path.to_string() }
}

fn main() {
    let lines = vec![String::from("ana /cart"), String::from("ben /checkout")];
    for line in &lines {
        let request = parse(line);
        println!("{} {}", request.user, request.path);
    }
}
