use std::fs::read_to_string;

enum Location {
    Exact {x:i32, y:i32},
    Relative(Box<Location>),
    Between {l1: Box<Location>, l2: Box<Location>},
}

pub fn day7() {
    let input = read_to_string("input/day7.txt").unwrap();
}
