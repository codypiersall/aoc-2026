use std::collections::HashMap;
use std::fs::read_to_string;

#[derive(Debug)]
struct Xy {
    x: i32,
    y: i32,
}
impl Xy {
    fn new(x: i32, y: i32) -> Self {
        Self { x: x, y: y }
    }
}

#[derive(Debug)]
struct Map<'a> {
    instructions: HashMap<&'a str, Instruction<'a>>,
    known_locations: HashMap<&'a str, Xy>,
}

impl<'a> Map<'a> {
    fn new(instructions: HashMap<&'a str, Instruction<'a>>) -> Self {
        Map {
            instructions: instructions,
            known_locations: HashMap::new(),
        }
    }
}

#[derive(Debug)]
enum Instruction<'a> {
    Exact { pos: Xy },
    Between { a: &'a str, b: &'a str },
    Relative { pos: Xy, loc: &'a str },
}

fn xy(s: &str) -> (i32, i32) {
    let (x, y) = s.split_once(",").unwrap();
    let x: i32 = x.parse().unwrap();
    let y: i32 = y.parse().unwrap();
    (x, y)
}

pub fn day7() {
    let input = read_to_string("input/day7.txt").unwrap();
    let instructions: HashMap<&str, Instruction> = input
        .trim()
        .lines()
        .map(|line| {
            println!("{line}");
            let parts: Vec<&str> = line.split(" ").collect();
            assert!(parts.len() >= 4);
            let name: &str = parts[0];
            if parts[2] == "between" {
                (
                    name,
                    Instruction::Between {
                        a: parts[3],
                        b: parts[5],
                    },
                )
            } else if parts[2] == "at" {
                let (x, y) = xy(parts[3]);
                (name, Instruction::Exact { pos: Xy::new(x, y) })
            } else if parts[3] == "from" {
                let (x, y) = xy(parts[2]);
                (
                    name,
                    Instruction::Relative {
                        pos: Xy::new(x, y),
                        loc: parts[4],
                    },
                )
            } else {
                panic!("Impossible");
            }
        })
        .collect();
    let map = Map::new(instructions);
    println!("map: {map:?}")
}
