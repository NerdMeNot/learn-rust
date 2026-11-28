mod heap;

struct Request {
    user: &'static str,
    path: String,
}

fn parse(line: &str) -> Request {
    let (user, path) = line.split_once(' ').unwrap_or(("anonymous", line));
    // Gives up the String so its &str can be 'static. It is never freed.
    let user: &'static str = Box::leak(user.to_string().into_boxed_str());
    Request { user, path: path.to_string() }
}

fn main() {
    for n in 1..=100_000 {
        let line = format!("user{} /cart", n % 50);
        let request = parse(&line);
        assert!(!request.user.is_empty() && !request.path.is_empty());
        if n == 1_000 || n == 10_000 || n == 100_000 {
            let live = heap::LIVE.load(std::sync::atomic::Ordering::Relaxed);
            println!("after {n:>7} requests: {live:>7} bytes still allocated");
        }
    }
}
