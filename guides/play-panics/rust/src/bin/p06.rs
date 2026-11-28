fn find(xs: &[i32], want: i32) -> Option<usize> {
    let (mut lo, mut hi) = (0, xs.len());
    while lo <= hi {
        let m = (lo + hi) / 2;
        if xs[m] == want {
            return Some(m);
        }
        if xs[m] < want { lo = m + 1 } else { hi = m }
    }
    None
}

fn main() {
    println!("{:?}", find(&[1, 3, 5, 7], 5));
    println!("{:?}", find(&[1, 3, 5, 7], 9));
}
