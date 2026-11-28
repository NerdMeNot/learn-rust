fn main() {
    let items: usize = 47;
    for per_page in ["10", "25", "0"] {
        let per: usize = per_page.parse().unwrap();
        println!("{per} per page: {} pages", items.div_ceil(per));
    }
}
