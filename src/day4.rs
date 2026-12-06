use std::fs::read_to_string;

const THING: &'static [u8] = b"roygbv";

fn barcode_matches(barcode: &[u8], program: &[u8]) -> bool {
    for (c1, c2) in std::iter::zip(barcode, program.iter().cycle()) {
        if *c1 == b'?' {
            continue;
        }
        if c1 != c2 {
            return false;
        }
    }
    return true;
}

/// breadth-first search to see if we can find a matching program
fn min_program_recurse(barcode: &[u8], prog_so_far: &[u8]) -> Option<Vec<u8>> {
    if prog_so_far.len() >= barcode.len() {
        // we are on a bad path
        return None;
    }
    let nextind = prog_so_far.len();
    if barcode[nextind] != b'?' {
        // in this case we *know* the next character so no worries
        let mut new_test: Vec<u8> = prog_so_far.into();
        new_test.push(barcode[nextind]);
        if barcode_matches(barcode, &new_test) {
            return Some(new_test);
        }
        return min_program_recurse(barcode, &new_test);
    }
    for char in THING {
        let mut new_test: Vec<u8> = prog_so_far.into();
        new_test.push(*char);
        if barcode_matches(barcode, &new_test) {
            return Some(new_test.into());
        }
    }

    let mut best: Vec<u8> = barcode.into();
    for char in THING {
        let mut new_test: Vec<u8> = prog_so_far.into();
        new_test.push(*char);
        match min_program_recurse(barcode, &new_test) {
            Some(thing) => {
                if thing.len() < best.len() {
                    best = thing
                }
            }
            None => {}
        };
    }
    Some(best)
}

/// finds the minimum program that can be used to print the barcode using
fn min_program(barcode: &[u8]) -> Vec<u8> {
    if barcode.len() == 1 {
        return barcode.into();
    }
    match min_program_recurse(barcode, b"") {
        Some(thing) => {
            // println!(
            //     "Found {} for {}",
            //     thing.escape_ascii(),
            //     barcode.escape_ascii()
            // );
            return thing;
        }
        None => {
            let bc = String::from_utf8(barcode.into()).unwrap();
            println!("Really goofed up! did not find match for barcode {bc}")
        }
    }
    panic!("Bad programming");
}

pub fn day4() {
    // eventually one realizes that the problem inputs are regular expressions,
    // and we need to come up with a string it matches... with the caveat that
    // our string is repeated and the repetition of our string doesn't count.

    assert!(min_program(b"rgbrgbrgbr") == b"rgb");
    assert!(barcode_matches(b"?rv", b"vr"));
    assert!(min_program(b"?rv") == b"vr");
    assert!(min_program(b"o??v???y").len() == 5);
    assert!(min_program(b"??bg?v??").len() == 4);
    assert!(min_program(b"??b?????").len() == 1);
    let input = read_to_string("day4/input.txt").unwrap();

    let answer: usize = input.lines().map(|x| min_program(x.as_bytes()).len()).sum();
    println!("Day 4 part 1: {answer}");
    // for (line) in input.lines().enumerate() {
    //     // TODO solve puzzle
    //     min_program(line.as_bytes());
    // }
}
