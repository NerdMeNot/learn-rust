fn main() {
    let mut deck = vec!["ace", "king", "queen"];
    for round in 1..=4 {
        let card = deck.swap_remove(0);
        println!("round {round}: {card}");
    }
}
