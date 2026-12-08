use std::collections::{BTreeSet, BTreeMap};
use std::fs::read_to_string;

/// the state for the wacky microwave for the elves
struct State {
    /// number of operations so far
    ops: i32,
    /// current displayed value
    value: i32,
}

impl State {
    fn new() -> State {
        State { ops: 0, value: 0 }
    }
    /// append `a` to `value`
    fn append(&self, a: i32) -> State {
        State {
            ops: self.ops + 1,
            value: self.value * 10 + a,
        }
    }
    /// multiply current value with `a`
    fn mult(&self, a: i32) -> State {
        State {
            ops: self.ops + 1,
            value: self.value * a,
        }
    }
    fn div(&self, a: i32) -> State {
        State {
            ops: self.ops + 1,
            value: self.value / a,
        }
    }
    /// replace all instances of `a` with `b`
    fn replace(&self, a: i32, b: i32) -> State {
        let astr = a.to_string();
        let bstr = b.to_string();

        State {
            ops: self.ops + 1,
            value: self
                .value
                .to_string()
                .replace(&astr, &bstr)
                .parse()
                .unwrap(),
        }
    }
    /// replace displayed value with digits of octal representation
    fn oct(&self) -> State {
        let str = format!("{:o}", self.value);
        let new: i32 = str.parse().unwrap();
        State {
            ops: self.ops + 1,
            value: new,
        }
    }
    /// remove the character farthest right
    fn bksp(&self) -> State {
        if self.value < 10 {
            State {
                ops: self.ops + 1,
                value: 0,
            }
        } else {
            let astr = self.value.to_string();
            State {
                ops: self.ops + 1,
                value: astr[0..astr.len() - 1].parse().unwrap(),
            }
        }
    }
}

// return a closure that can call the right method
fn parse_cmd(button: &str) -> Box<dyn Fn(&State) -> State> {
    let op = button.strip_prefix("[").unwrap().strip_suffix("]").unwrap();
    if op.starts_with("*") {
        let a = op.get(1..op.len()).unwrap().parse().unwrap();
        return Box::new(move |s| s.mult(a));
    } else if op.starts_with("/") {
        let a = op.get(1..op.len()).unwrap().parse().unwrap();
        return Box::new(move |s| s.div(a));
    } else if op == "oct" {
        return Box::new(|x| x.oct());
    } else if op == "bksp" {
        return Box::new(|x| x.bksp());
    } else if op.contains("->") {
        let a: i32 = op[0..1].parse().unwrap();
        let b: i32 = op[op.len() - 1..op.len()].parse().unwrap();
        return Box::new(move |x| x.replace(a, b));
    } else {
        let a = op.parse().unwrap();
        return Box::new(move |x| x.append(a));
    }
}

// return a map from value -> num_ops,
fn walk(
    state: &State,
    commands: &[Box<dyn Fn(&State) -> State>],
    max_depth: i32,
    map: &mut BTreeMap<i32, i32>,
) {
    if state.ops == max_depth {
        return;
    }
    for command in commands {
        let new = command(state);
        match map.get(&new.value) {
            Some(x) => {
                if new.ops < *x {
                    map.insert(new.value, new.ops);
                    walk(&new, &commands, max_depth, map);
                } else {
                    continue;
                }
            }
            None => {
                map.insert(new.value, new.ops);
                walk(&new, &commands, max_depth, map);
            }
        }
    }
}

// like walk1 but the terminating condition is if the value is > 9999
fn walk2(
    state: &State,
    commands: &[Box<dyn Fn(&State) -> State>],
    max_val: i32,
    set: &mut BTreeSet<i32>,
) {
    for command in commands {
        let new = command(state);
        if new.value > max_val {
            continue
        }
        match set.get(&new.value) {
            Some(_) => {
                continue;
            }
            None => {
                set.insert(new.value);
                walk2(&new, &commands, max_val, set);
            }
        }
    }
}

pub fn day5() {
    let f = read_to_string("input/day5.txt").unwrap();
    let ops: Vec<Box<dyn Fn(&State) -> State>> =
        f.trim().split(" ").map(|x| parse_cmd(x)).collect();
    let state = State::new();

    let mut btree = BTreeMap::new();
    walk(&state, &ops, 3, &mut btree);
    let sum: i32 = btree.keys().sum();
    println!("day 5 part 1: {sum}");

    let mut btree2 = BTreeSet::new();
    walk2(&state, &ops, 9999, &mut btree2);
    let sum2: i32 = btree2.iter().sum();
    println!("day 5 part 2: {sum2}");
}
