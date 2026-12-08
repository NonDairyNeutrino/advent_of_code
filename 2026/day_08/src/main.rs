use std::{
    env::args,
    fs::File,
    io::{BufRead, BufReader, Lines},
    path::Path,
};

fn parse_input() -> (String, usize, usize) {
    let args: Vec<String> = args().collect();
    let path: &Path = Path::new(&args[1]);
    let file: File = File::open(path).unwrap();
    let lineterator: Lines<BufReader<File>> = BufReader::new(file).lines();

    let mut seed: String = String::new();
    let mut start: usize = 0;
    let mut length: usize = 0;
    for line in lineterator {
        let l: &str = line.as_ref().unwrap();
        if l.starts_with("Seed: ") {
            seed = l.strip_prefix("Seed: ").unwrap().to_owned();
        } else if l.starts_with("Password start: ") {
            start = l
                .strip_prefix("Password start: ")
                .unwrap()
                .to_owned()
                .parse()
                .unwrap();
        } else if l.starts_with("Password length: ") {
            length = l
                .strip_prefix("Password length: ")
                .unwrap()
                .to_owned()
                .parse()
                .unwrap();
        }
    }
    return (seed, start, length);
}

fn main() {
    let (seed, start, length) = parse_input();
    println!("seed: {seed}, start: {start}, length: {length}");
}
