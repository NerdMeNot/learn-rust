fn grade(score: u32) -> char {
    match score / 10 {
        9 | 10 => 'A',
        8 => 'B',
        7 => 'C',
        0..=6 => 'F',
        _ => unreachable!("score {score}"),
    }
}

fn main() {
    for (exam, bonus) in [(88, 5), (97, 15)] {
        println!("{exam} + {bonus}: {}", grade(exam + bonus));
    }
}
