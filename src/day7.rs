use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::read_to_string;

#[derive(Debug, Clone, Copy)]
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
enum Instruction<'a> {
    Exact { pos: Xy },
    Between { a: &'a str, b: &'a str },
    Relative { offset: Xy, loc: &'a str },
}

#[derive(Debug)]
struct Map<'a> {
    instructions: HashMap<&'a str, Instruction<'a>>,
    known_locations: RefCell<HashMap<&'a str, Xy>>,
}

impl<'a> Map<'a> {
    fn new(instructions: HashMap<&'a str, Instruction<'a>>) -> Self {
        Map {
            instructions: instructions,
            known_locations: RefCell::new(HashMap::new()),
        }
    }
    fn coords(&self, loc: &'a str) -> Xy {
        {
            let locs = self.known_locations.borrow();
            if let Some(v) = locs.get(loc) {
                return *v;
            }
        }
        match self.instructions[loc] {
            Instruction::Exact { pos } => pos,
            Instruction::Between { a, b } => {
                let apos = self.coords(a);
                let bpos = self.coords(b);
                let pos = Xy {
                    x: (apos.x + bpos.x) / 2,
                    y: (apos.y + bpos.y) / 2,
                };
                self.known_locations.borrow_mut().insert(loc, pos);
                pos
            }
            Instruction::Relative { offset, loc } => {
                let loc_pos = self.coords(loc);
                self.known_locations.borrow_mut().insert(loc, loc_pos);
                Xy {
                    x: loc_pos.x + offset.x,
                    y: loc_pos.y + offset.y,
                }
            }
        }
    }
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
                        offset: Xy::new(x, y),
                        loc: parts[4],
                    },
                )
            } else {
                panic!("Impossible");
            }
        })
        .collect();
    let map = Map::new(instructions);
    let xy = map.coords("SHOVEL");
    println!("day 7 part 1 = {},{}", xy.x, xy.y)
}
