fn main() {
    let grid = vec![vec![1, 2, 3], vec![4, 5, 6]];
    let (rows, cols) = (grid.len(), grid[0].len());
    for c in 0..cols {
        for r in 0..rows {
            print!("{} ", grid[c][r]);
        }
        println!();
    }
}
