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

fn is_square(corners: [(usize, usize); 4]) -> bool {
    // squares can't have two corners that are at the same point
    for i in 0..(corners.len() - 1) {
        let corner1: (usize, usize) = corners[i];
        for j in (i + 1)..corners.len() {
            let corner2: (usize, usize) = corners[j];
            if corner1 == corner2 {
                return false;
            }
        }
    }

    let mut distances: Vec<usize> = Vec::with_capacity(6);
    // effectively make a flattened upper-triangular distance matrix
    for i in 0..(corners.len() - 1) {
        let corner1: (usize, usize) = corners[i];
        for j in (i + 1)..corners.len() {
            let corner2: (usize, usize) = corners[j];
            distances.push(distance(corner1, corner2))
        }
    }

    // count each unique distance
    // get unique distances
    let mut unique_dists: Vec<usize> = distances.clone();
    unique_dists.sort();
    unique_dists.dedup();
    // initialize distance counts
    let mut dist_counts: Vec<u8> = Vec::with_capacity(unique_dists.len()); // there are 6 distances
    for _ in 0..dist_counts.capacity() {
        dist_counts.push(0);
    }
    // match indices to counts and increment
    for d in distances.iter() {
        for (i, ud) in unique_dists.iter().enumerate() {
            if *d == *ud {
                dist_counts[i] += 1;
            }
        }
    }

    if dist_counts.iter().any(|e| *e == 4) {
        println!("corners: {corners:?}, distances: {:?}", distances);
        return true;
    } else {
        return false;
    }
}

fn count_squares(trees: Vec<(usize, usize)>) -> u64 {
    let mut sq_count: u64 = 0;

    // check if current element is the top-left corner of a square
    for i in 0..(trees.len() - 3) {
        let tree1: (usize, usize) = trees[i];
        for j in (i + 1)..(trees.len() - 2) {
            let tree2: (usize, usize) = trees[j];
            for k in (j + 1)..(trees.len() - 1) {
                let tree3: (usize, usize) = trees[k];
                for l in (k + 1)..trees.len() {
                    let tree4: (usize, usize) = trees[l];
                    if is_square([tree1, tree2, tree3, tree4]) {
                        sq_count += 1;
                    }
                }
            }
        }
    }

    return sq_count;
}

fn main() {
    let grid: Vec<Vec<char>> = parse_input();

    // collect the positions of all the trees in the grid
    let mut trees: Vec<(usize, usize)> = Vec::new();
    for (i, row) in grid.iter().enumerate() {
        for (j, col) in row.iter().enumerate() {
            if is_tree(*col) {
                trees.push((i, j));
            }
        }
    }
    println!("{} trees found", trees.len());

    let sq_count: u64 = count_squares(trees);
    println!("Number of squares: {sq_count}")
}
