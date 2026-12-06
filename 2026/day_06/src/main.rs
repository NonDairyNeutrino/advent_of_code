use std::{
    collections::HashSet,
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

#[derive(Debug)]
struct Node {
    id: usize,
    neighbors: Vec<Node>,
}
impl Node {
    fn new(id: usize) -> Node {
        return Node {
            id,
            neighbors: Vec::new(),
        };
    }
    fn add_neighbor(&mut self, neighbor: Node) {
        self.neighbors.push(neighbor);
    }
}

fn main() {
    let lineterator: Lines<BufReader<File>> = parse_input();
    // build the graph
    let mut nodes: Vec<Node> = Vec::new();
    for line in lineterator {
        let mut id: usize = 0;
        let mut neighbors: Vec<Node> = Vec::new();
        for (i, e) in line.unwrap().split('-').enumerate() {
            if i == 0 {
                id = e.parse().unwrap();
            } else {
                for neighbor in e.split(',') {
                    let neighbor_id: usize = neighbor.parse().unwrap();
                    neighbors.push(Node::new(neighbor_id));
                }
            }
        }
        let node: Node = Node { id, neighbors };
        nodes.push(node);
    }
    for node in nodes {
        println!("{node:?}");
    }
    // remove the corners and edges of the grid repeatedly until there is only one element left
}
