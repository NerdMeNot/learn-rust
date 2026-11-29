//! Writes a corpus to index: `gen <dir> <files>`. The same arguments always write the
//! same files, so every count on the page comes out the same on every run.
use std::{fs, path::PathBuf};

/// A small random-number generator (xorshift), seeded, so the text is the same every time.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("usage: gen <dir> <files>"));
    let files: usize = args.next().and_then(|n| n.parse().ok()).expect("usage: gen <dir> <files>");

    // 2,000 made-up words of three syllables. Lower numbers are picked more often, as in
    // real text, where "the" is everywhere and "indexer" is rare.
    let syllables = [
        "ka", "ri", "to", "ne", "su", "mo", "la", "vi", "da", "pe", "bo", "gu", "ze", "fi", "ho",
        "ju", "wa", "xe", "yo", "ci",
    ];
    let vocabulary: Vec<String> = (0..2000)
        .map(|i: usize| {
            format!("{}{}{}", syllables[i % 10], syllables[i / 10 % 10], syllables[i / 100])
        })
        .collect();

    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for f in 0..files {
        let sub = dir.join(format!("d{:02}", f / 1000));
        fs::create_dir_all(&sub).unwrap();
        let mut text = String::new();
        for _line in 0..10 {
            for w in 0..20 {
                let pick = (rng.next() % 2000).min(rng.next() % 2000) as usize;
                if w > 0 {
                    text.push(' ');
                }
                text.push_str(&vocabulary[pick]);
            }
            text.push('\n');
        }
        fs::write(sub.join(format!("f{f:05}.txt")), text).unwrap();
    }
    println!("wrote {files} files to {}", dir.display());
}
