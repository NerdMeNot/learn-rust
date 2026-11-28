fn main() {
    let full = "Đặng Thái Sơn";
    let space = full.chars().position(|c| c == ' ').unwrap();
    println!("space at {space}");
    println!("family name: {}", &full[..space]);
}
