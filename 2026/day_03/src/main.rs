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

fn get_arc_indices(
    bounds: (usize, usize),
    pos: (usize, usize),
    radius: usize,
) -> Vec<Vec<(usize, usize)>> {
    let (nrows, ncols) = bounds;
    let mut indices: Vec<Vec<(usize, usize)>> = Vec::with_capacity(4);

    // top-right quadrant
    let mut top_right: Vec<(usize, usize)> = Vec::new();
    for i in 0..radius {
        if i <= pos.0 && pos.0 - i < nrows && i <= pos.1 + radius && pos.1 + radius - i < ncols {
            let row: usize = pos.0 - i;
            let col: usize = pos.1 + radius - i;
            top_right.push((row, col));
        }
    }
    indices.push(top_right);

    // top-left quadrant
    let mut top_left: Vec<(usize, usize)> = Vec::new();
    for i in 0..radius {
        if radius <= pos.0 + i && pos.0 + i < nrows + radius && i <= pos.1 && pos.1 - i < ncols {
            let row: usize = pos.0 + i - radius;
            let col: usize = pos.1 - i;
            top_left.push((row, col));
        }
    }
    indices.push(top_left);

    // bottom-left quadrant
    let mut bottom_left: Vec<(usize, usize)> = Vec::new();
    for i in 0..radius {
        if pos.0 + i < nrows && radius <= pos.1 + i && pos.1 + i < ncols + radius {
            let row: usize = pos.0 + i;
            let col: usize = pos.1 + i - radius;
            bottom_left.push((row, col));
        }
    }
    indices.push(bottom_left);

    // bottom-right quadrant
    let mut bottom_right: Vec<(usize, usize)> = Vec::new();
    for i in 0..radius {
        if i <= pos.0 + radius && pos.0 + radius < nrows + i && pos.1 + i < ncols {
            let row: usize = pos.0 + radius - i;
            let col: usize = pos.1 + i;
            bottom_right.push((row, col));
        }
    }
    indices.push(bottom_right);

    return indices;
}

/// Calculate the chessboard distance between two points on a grid
fn distance(pos_a: (usize, usize), pos_b: (usize, usize)) -> usize {
    let drow: usize = pos_a.0.abs_diff(pos_b.0);
    let dcol: usize = pos_a.1.abs_diff(pos_b.1);
    let dist: usize = drow + dcol;
    return dist;
}

fn count_squares(grid: &Vec<Vec<char>>, row: &[char], i: usize, j: usize) -> u64 {
    let nrows: usize = grid.len();
    let value: char = grid[i][j];
    let mut sq_count: u64 = 0;

    // // check if current element is the top-left corner of a square
    // if is_tree(value) {
    //     // scan through the same row
    //     for (jp, colp) in row.iter().enumerate() {
    //         // except only do something once the row-scan gets passed the current index
    //         // and if the element is the top-right corner
    //         if j < jp && is_tree(*colp) {
    //             // one leg for both height and width because it's a square
    //             let leg: usize = jp - j;
    //             // prevent indexing past the ends of the grid
    //             // check if the bottom-left is a tree
    //             // check if the bottom-right is a tree
    //             if i + leg < nrows && is_tree(grid[i + leg][j]) && is_tree(grid[i + leg][jp]) {
    //                 sq_count += 1;
    //             } else {
    //                 sq_count += 0; // yes this doesn't do anything but is here for communication
    //             }
    //         } else {
    //             sq_count += 0; // yes this doesn't do anything but is here for communication
    //         }
    //     }
    // } else {
    //     sq_count += 0; // yes this doesn't do anything but is here for communication
    // }

    return sq_count;
}

fn main() {
    let grid: Vec<Vec<char>> = parse_input();
    let nrows: usize = grid.len();
    let ncols: usize = grid[0].len();
    let mut sq_count: u64 = 0;
    // scan through the grid to find each tree
    for (i, row) in grid.iter().enumerate() {
        for (j, _) in row.iter().enumerate() {
            // sq_count += count_squares(&grid, row, i, j);
            let bounds = (nrows, ncols);
            let pos = (i, j);
            let radius = 2;
            let arc_indices: Vec<Vec<(usize, usize)>> = get_arc_indices(bounds, pos, radius);
            // there needs to be at least one element in each quadrant
            // therefore it's not enough if the center is a tree and included in the square
            if arc_indices.iter().any(|e| e.is_empty()) {
                continue;
            } else {
                let mut corners: Vec<(usize, usize)> = Vec::with_capacity(4);
                for (i, quadrant) in arc_indices.iter().enumerate() {
                    for p in quadrant {
                        if is_tree(grid[p.0][p.1]) && i <= 1 {
                            corners.push(*p);
                            break;
                        } else if is_tree(grid[p.0][p.1]) && 1 < i && distance(*p, corners[1]) == d
                        {
                        }
                    }
                    if corners.len() == 2 {
                        let d: usize = distance(corners[0], corners[1]);
                    }
                }
            }
        }
    }
    println!("Number of squares: {sq_count}")
}
