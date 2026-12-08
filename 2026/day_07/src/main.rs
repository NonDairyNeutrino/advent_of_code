use std::{
    env::args,
    fs::File,
    io::{BufRead, BufReader, Lines},
    path::Path,
};

fn parse_input() {
    let args: Vec<String> = args().collect();
    let path: &Path = Path::new(&args[1]);
    let file: File = File::open(path).unwrap();
    let lines: Lines<BufReader<File>> = BufReader::new(file).lines();
}

fn main() {
    println!("Hello, world!");
}
