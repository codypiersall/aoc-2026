use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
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

#[derive(Debug, Clone, Copy)]
enum Instruction<'a> {
    Exact { pos: Xy },
    Between { a: &'a str, b: &'a str },
    Relative { offset: Xy, loc: &'a str },
    RelativeReversed { offset: Xy, loc: &'a str },
    // loc is the leftmost part of the instruction
    Beyond { loc: &'a str, other: &'a str },
}

impl<'a> Instruction<'a> {
    fn dependencies(&self) -> Vec<&'a str> {
        match self {
            Instruction::Exact { .. } => vec![],
            Instruction::Between { a, b } => vec![a, b],
            Instruction::Relative { loc, .. } => vec![loc],
            Instruction::RelativeReversed { loc, .. } => vec![loc],
            Instruction::Beyond { loc, other } => vec![loc, other],
        }
    }
}

#[derive(Debug)]
struct Map<'a> {
    instructions: HashMap<&'a str, Vec<Instruction<'a>>>,
    known_locations: RefCell<HashMap<&'a str, Xy>>,
    idx: RefCell<HashMap<&'a str, usize>>,
}

impl<'a> Map<'a> {
    fn new(instructions: HashMap<&'a str, Vec<Instruction<'a>>>) -> Self {
        let map = Map {
            instructions: instructions,
            known_locations: RefCell::new(HashMap::new()),
            idx: RefCell::new(HashMap::new()),
        };
        map.solve();
        map
    }
    fn solve(&self) {
        let mut unsolved_instructions: HashSet<&str> = self.instructions.keys().cloned().collect();
        // start with all the "is at" nodes
        // find all nodes that refer to them
        // eventually we will have all nodes figured out???
        for (name, instructions) in &self.instructions {
            for instr in instructions {
                match instr {
                    Instruction::Exact { pos } => {
                        let mut known = self.known_locations.borrow_mut();
                        known.insert(name, *pos);
                        unsolved_instructions.remove(name);
                    }
                    _ => {}
                }
            }
        }
        loop {
            let mut this_round_solved: HashSet<&str> = HashSet::new();
            for name in &unsolved_instructions {
                for instruction in self.instructions.get(name).unwrap() {
                    if instruction
                        .dependencies()
                        .iter()
                        .all(|x| !unsolved_instructions.contains(x))
                    {
                        let xy = self.do_instruction(instruction);
                        this_round_solved.insert(name);
                        let mut known = self.known_locations.borrow_mut();
                        known.insert(name, xy);
                    }
                }
            }
            // exit condition
            if this_round_solved.len() == 0 {break}
            println!("this round solved {this_round_solved:?}");
            this_round_solved.iter().for_each(|x| {unsolved_instructions.remove(x);});
        }
    }
    fn do_instruction(&self, instr: &Instruction<'a>) -> Xy {
        match instr {
            Instruction::Exact { pos } => *pos,
            Instruction::Between { a, b } => {
                let apos = self.coords(a);
                let bpos = self.coords(b);
                let pos = Xy {
                    x: (apos.x + bpos.x) / 2,
                    y: (apos.y + bpos.y) / 2,
                };
                pos
            }
            Instruction::Relative { offset, loc } => {
                let loc_pos = self.coords(loc);
                Xy {
                    x: loc_pos.x + offset.x,
                    y: loc_pos.y + offset.y,
                }
            }
            Instruction::RelativeReversed { offset, loc } => {
                let loc_pos = self.coords(loc);
                Xy {
                    x: loc_pos.x - offset.x,
                    y: loc_pos.y - offset.y,
                }
            }
            Instruction::Beyond { loc, other } => {
                let locpos = self.coords(loc);
                let otherpos = self.coords(other);
                let pos = Xy {
                    x: 2 * locpos.x - otherpos.x,
                    y: 2 * locpos.y - otherpos.y,
                };
                pos
            }
        }
    }
    fn coords(&self, loc: &'a str) -> Xy {
        let locs = self.known_locations.borrow();
        if let Some(v) = locs.get(loc) {
            return *v;
        }
        panic!("Oh I thought we fixed this!");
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
    let mut instructions: HashMap<&str, Vec<Instruction>> = HashMap::new();
    input.trim().lines().for_each(|line| {
        let parts: Vec<&str> = line.split(" ").collect();
        assert!(parts.len() >= 4);
        let name: &str = parts[0];
        if parts[2] == "between" {
            let a = parts[3];
            let b = parts[5];
            let inst = Instruction::Between { a: a, b: b };
            instructions
                .entry(name)
                .and_modify(|x| x.push(inst))
                .or_insert(vec![inst]);
            let ainst = Instruction::Beyond {
                loc: name,
                other: b,
            };
            instructions
                .entry(a)
                .and_modify(|x| x.push(ainst))
                .or_insert(vec![ainst]);
            let binst = Instruction::Beyond {
                loc: name,
                other: a,
            };
            instructions
                .entry(b)
                .and_modify(|x| x.push(binst))
                .or_insert(vec![binst]);
        } else if parts[2] == "at" {
            let (x, y) = xy(parts[3]);
            let inst = Instruction::Exact { pos: Xy::new(x, y) };
            instructions
                .entry(name)
                .and_modify(|x| x.push(inst))
                .or_insert(vec![inst]);
        } else if parts[3] == "from" {
            let (x, y) = xy(parts[2]);
            let inst = Instruction::Relative {
                offset: Xy::new(x, y),
                loc: parts[4],
            };
            instructions
                .entry(name)
                .and_modify(|x| x.push(inst))
                .or_insert(vec![inst]);
            let revinst = Instruction::RelativeReversed {
                offset: Xy::new(x, y),
                loc: name,
            };
            instructions
                .entry(parts[4])
                .and_modify(|x| x.push(revinst))
                .or_insert(vec![revinst]);
        } else {
            panic!("Impossible");
        }
    });
    let map = Map::new(instructions);

    let part1_xy = map.coords("SHOVEL");
    println!("day 7 part 1 = {},{}", part1_xy.x, part1_xy.y);
    let part2_xy = map.coords("X");
    println!("day 7 part 1 = {},{}", part2_xy.x, part2_xy.y);
}
