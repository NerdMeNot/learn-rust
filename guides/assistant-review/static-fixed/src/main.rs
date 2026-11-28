mod heap;

// The request borrows from the line it was parsed from, for as long as the line lives.
struct Request<'a> {
    user: &'a str,
    path: &'a str,
}

fn parse(line: &str) -> Request<'_> {
    let (user, path) = line.split_once(' ').unwrap_or(("anonymous", line));
    Request { user, path }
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
