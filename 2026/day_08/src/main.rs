use std::{
    env::args,
    fs::File,
    io::{BufRead, BufReader, Lines},
    path::Path,
};

struct Seed {
    init: String,
    length: usize,
    value: String,
}
impl Seed {
    fn new(init: String) -> Seed {
        let length: usize = init.len();
        let value: String = init.clone();
        return Seed {
            init,
            length,
            value,
        };
    }
    fn len(&self) -> usize {
        return self.value.len();
    }
    fn get_extension_n(&self, n: usize) -> Vec<char> {
        let extension: Vec<char> = self.value[(n - 1)..=(2 * (n - 1))]
            .chars()
            .collect::<Vec<char>>();
        return extension;
    }
    fn extend(&mut self, extension: String) {
        // On each step N (starting with N=1),
        // find the N letters that start from the Nth letter in the string, and
        // copy those letters in the reverse order to the end of the string.
        extension.reverse();
        seed.append(&mut extension);
        println!("new seed length: {}", seed.len());
        return seed.to_vec();
    }
}

fn parse_input() -> (Vec<char>, usize, usize) {
    let args: Vec<String> = args().collect();
    let path: &Path = Path::new(&args[1]);
    let file: File = File::open(path).unwrap();
    let lineterator: Lines<BufReader<File>> = BufReader::new(file).lines();

    let mut seed: Vec<char> = Vec::new();
    let mut start: usize = 0;
    let mut length: usize = 0;
    for line in lineterator {
        let l: &str = line.as_ref().unwrap();
        if l.starts_with("Seed: ") {
            seed = l
                .strip_prefix("Seed: ")
                .unwrap()
                .to_owned()
                .chars()
                .collect();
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

fn step(seed: &mut Vec<char>, n: usize) -> Vec<char> {
    // On each step N (starting with N=1),
    // find the N letters that start from the Nth letter in the string, and
    // copy those letters in the reverse order to the end of the string.
    let mut extension: Vec<char> = seed[(n - 1)..=(2 * (n - 1))].to_vec();
    extension.reverse();
    seed.append(&mut extension);
    println!("new seed length: {}", seed.len());
    return seed.to_vec();
}

fn extend(mut seed: &mut Vec<char>, final_seed_length: usize) -> String {
    let mut n: usize = 1;
    while seed.len() < final_seed_length {
        step(&mut seed, n);
        n += 1;
    }
    let final_seed: String = seed.iter().collect::<String>();
    return final_seed;
}

fn get_password(seed: &mut Vec<char>, start: usize, length: usize) -> String {
    seed[(start - 1)..(start + length - 1)]
        .iter()
        .collect::<String>()
        .to_string()
}

fn main() {
    let (mut seed, start, length) = parse_input();
    println!("seed: {seed:?}, start: {start}, length: {length}");

    let final_seed: String = extend(&mut seed, start + length);
    println!("final seed: {final_seed}");
    let password: String = get_password(&mut seed, start, length);
    println!("password: {password}");
}

#[cfg(test)]
mod tests {
    use super::*;
    const START: usize = 60;
    const LENGTH: usize = 8;

    #[test]
    fn step_1() {
        let mut seed: Vec<char> = "abcde".chars().collect();
        let n: usize = 1;
        let stepped: String = step(&mut seed, n).iter().collect();
        assert_eq!(stepped, "abcdea")
    }

    #[test]
    fn step_2() {
        let mut seed: Vec<char> = "abcdea".chars().collect();
        let n: usize = 2;
        let stepped: String = step(&mut seed, n).iter().collect();
        assert_eq!(stepped, "abcdeacb")
    }

    #[test]
    fn extend_full() {
        let mut seed: Vec<char> = "abcde".chars().collect();
        let final_seed_length: usize = START + LENGTH;
        let final_seed: String = extend(&mut seed, final_seed_length);
        assert_eq!(
            final_seed,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        )
    }

    #[test]
    fn password_full() {
        let mut seed: Vec<char> =
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
                .chars()
                .collect();
        let password: String = get_password(&mut seed, START, LENGTH);
        assert_eq!(password, "dceacbed")
    }

    #[test]
    fn part_2() {
        let mut seed: Vec<char> = "abcde".chars().collect();
        let final_seed_length: usize = START + LENGTH + 100000000000000;
        let final_seed: String = extend(&mut seed, final_seed_length);
        let password: String = get_password(
            &mut final_seed.chars().collect(),
            START + 100000000000000,
            LENGTH,
        );
        assert_eq!(password, "edebcaac")
    }
}
