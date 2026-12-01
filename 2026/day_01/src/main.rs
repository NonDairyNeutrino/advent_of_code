use std::{
    env::args,
    fs::File,
    io::{BufRead, BufReader, Lines},
    path::Path,
};

/// Takes an input file and returns a sorted list of the contents
fn parse_input() -> Vec<u64> {
    let args: Vec<String> = args().collect();
    let path: &Path = Path::new(&args[1]);
    let file: File = File::open(path).unwrap();
    let lineterator: Lines<BufReader<File>> = BufReader::new(file).lines();
    let mut ids: Vec<u64> = lineterator
        .map(|line| line.unwrap().parse().unwrap())
        .collect();
    ids.sort();
    return ids;
}

#[derive(Debug, PartialEq)]
struct Container {
    id: u64,
    count: u64,
}
impl Container {
    /// Create an empty Container
    fn new(id: u64) -> Container {
        return Container { id, count: 1 };
    }
    fn increment(&mut self) {
        // let (idx, _): (usize, &u64) = self.id.iter().enumerate().find(|(_, e)| **e == id).unwrap();
        self.count += 1;
    }
}

fn main() {
    let ids: Vec<u64> = parse_input(); // sorted
    // get number of unique ids
    let mut ids_clone = ids.clone();
    ids_clone.dedup();
    let cont_cnt: usize = ids_clone.len();

    let mut conts: Vec<Container> = Vec::with_capacity(cont_cnt);
    for id in ids {
        // search through containers to determine if the id is already in there
        // if so, increment
        let end: usize = conts.len();
        let mut i: usize = 0;
        for cont in conts.iter_mut() {
            if cont.id == id {
                cont.increment();
                break; // don't need to keep looking through the list once it's found
            } else {
                i += 1;
            }
        }
        // if the search goes through all of conts, then there doesn't alrady exist a
        // container for the id, so add it to the list
        if i == end {
            conts.push(Container::new(id));
        }
    }

    conts.sort_by_key(|e| e.count);
    // conts.reverse();
    let top3: &[Container] = &conts[..3];
    println!("3 most common containers are: {top3:?}");
    let sol: u64 = top3.iter().map(|e| e.id).product();
    println!("Product of top 3 ids is {sol}");
}
