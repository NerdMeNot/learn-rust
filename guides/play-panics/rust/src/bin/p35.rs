fn parse(packet: &[u8]) -> (&[u8], &[u8]) {
    packet.split_at(4)
}

fn main() {
    let packets: [&[u8]; 2] = [&[1, 0, 0, 9, 42, 43], &[1, 0]];
    for p in packets {
        let (header, body) = parse(p);
        println!("header {header:?}, body {body:?}");
    }
}
