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

fn is_tree(value: char) -> bool {
    value == '#'
}

fn count_squares(grid: &Vec<Vec<char>>, row: &[char], i: usize, j: usize) -> u64 {
    let nrows: usize = grid.len();
    let value: char = grid[i][j];
    let mut sq_count: u64 = 0;

    // check if current element is the top-left corner of a square
    if is_tree(value) {
        // scan through the same row
        for (jp, colp) in row.iter().enumerate() {
            // except only do something once the row-scan gets passed the current index
            // and if the element is the top-right corner
            if j < jp && is_tree(*colp) {
                // one leg for both height and width because it's a square
                let leg: usize = jp - j;
                // prevent indexing past the ends of the grid
                // check if the bottom-left is a tree
                // check if the bottom-right is a tree
                if i + leg < nrows && is_tree(grid[i + leg][j]) && is_tree(grid[i + leg][jp]) {
                    sq_count += 1;
                } else {
                    sq_count += 0; // yes this doesn't do anything but is here for communication
                }
            } else {
                sq_count += 0; // yes this doesn't do anything but is here for communication
            }
        }
    } else {
        sq_count += 0; // yes this doesn't do anything but is here for communication
    }
    return sq_count;
}

fn main() {
    let grid: Vec<Vec<char>> = parse_input();
    let mut sq_count: u64 = 0;
    // scan through the grid to find each tree
    for (i, row) in grid.iter().enumerate() {
        for (j, _) in row.iter().enumerate() {
            sq_count += count_squares(&grid, row, i, j);
        }
    }
    println!("{sq_count}")
}
