use std::{
    env::args,
    fs::File,
    io::{BufRead, BufReader, Lines},
    path::Path,
};

fn parse_input() -> Vec<Vec<char>> {
    let args: Vec<String> = args().collect();
    let path: &Path = Path::new(&args[1]);
    let file: File = File::open(path).unwrap();
    let lineterator: Lines<BufReader<File>> = BufReader::new(file).lines();
    let mut grid: Vec<Vec<char>> = Vec::new();
    for line in lineterator {
        let line_chars: Vec<char> = line.unwrap().chars().collect();
        grid.push(line_chars);
    }
    return grid;
}

fn main() {
    let grid: Vec<Vec<char>> = parse_input();
    let nrows: usize = grid.len();

    let mut sq_count: u64 = 0;
    // scan through the grid to find each tree
    for (i, row) in grid.iter().enumerate() {
        for (j, col) in row.iter().enumerate() {
            // once a tree is found
            if *col == '#' {
                // scan through the same row
                for (jp, colp) in row.iter().enumerate() {
                    // except only do something once the row-scan gets past the current index
                    if j < jp && *colp == '#' {
                        // one leg for both height and width because it's a square
                        let leg: usize = jp - j;
                        if i + leg < nrows && grid[i + leg][j] == '#' && grid[i + leg][jp] == '#' {
                            sq_count += 1;
                        }
                    }
                }
            }
        }
    }
    println!("{sq_count}")
}
