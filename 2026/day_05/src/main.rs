use std::{env::args, fs::File, io::Read, path::Path};

enum Operation {
    App(u8),
    Mul(u8),
    Div(u8),
    Rep(u8, u8),
    Bks,
}

fn parse_input() -> Vec<Operation> {
    let args: Vec<String> = args().collect();
    let path: &Path = Path::new(&args[1]);
    let mut file: File = File::open(path).unwrap();
    let mut buf: String = String::new();
    let _ = file.read_to_string(&mut buf);

    let mut buttons: Vec<&str> = buf.split_whitespace().collect();
    for button in buttons {
        // remove surrounding brackets
        let op: &str = button.strip_circumfix('[', ']').unwrap();
        if op.len() == 1 {
            let digit: u8 = op.parse().unwrap();
            Operation::App(digit);
        }
    }
    todo!()
}

struct Screen {
    val: String,
}
impl Screen {
    fn new() -> Screen {
        return Screen { val: 0.to_string() };
    }
    fn update() {
        todo!()
    }
}

fn main() {}
