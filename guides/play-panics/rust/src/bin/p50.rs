fn main() {
    let files: [&[u8]; 2] = [b"tea", b"caf\xe9"];
    for bytes in files {
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        println!("{text}");
    }
}
