use std::{env::args, fs::File, io::Read, path::Path};

fn parse_input() -> String {
    let args: Vec<String> = args().collect();
    let path: &Path = Path::new(&args[1]);
    let mut file: File = File::open(path).unwrap();
    let mut program: String = String::new();
    let _ = file.read_to_string(&mut program);
    return program.trim().to_owned();
}

struct Robot<'a> {
    pos: &'a str,
}
impl<'a> Robot<'a> {
    fn new() -> Robot<'a> {
        return Robot { pos: "r" };
    }
    fn next(&mut self) {
        let new_pos: &str = match self.pos {
            "r" => "o",
            "o" => "y",
            "y" => "g",
            "g" => "b",
            "b" => "v",
            "v" => "r",
            _ => panic!("Unknown position! Can't move."),
        };
        self.pos = new_pos;
    }
    fn mv(&mut self, target: &str) -> u8 {
        self.next();
        let mut dist: u8 = 1;
        while self.pos != target {
            self.next();
            dist += 1;
        }
        return dist;
    }
}

fn main() {
    let program: String = parse_input();
    let mut robot: Robot = Robot::new();
    let mut dist: u64 = 0;
    for target in program.chars() {
        let d: u8 = robot.mv(&target.to_string());
        println!("at {}; moved {d}", robot.pos);
        dist += d as u64;
    }
    println!("total path length: {dist}");
    println!("longest possible distance: {}", 6 * (program.len() - 1))
}
