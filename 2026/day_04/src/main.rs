use std::{
    env::args,
    fs::File,
    io::{BufRead, BufReader, Lines},
    path::Path,
};

fn parse_input() -> Lines<BufReader<File>> {
    let args: Vec<String> = args().collect();
    let path: &Path = Path::new(&args[1]);
    let file: File = File::open(path).unwrap();
    let lineterator: Lines<BufReader<File>> = BufReader::new(file).lines();
    return lineterator;
}

fn get_min_instruction_count(inst_seq: String) -> u64 {
    todo!()
}

fn main() {
    let lineterator = parse_input();
    let mut total_count: u64 = 0;
    for line in lineterator {
        let min_count: u64 = get_min_instruction_count(line.unwrap());
        total_count += min_count;
    }
    println!("Total count: {}", total_count)
}
