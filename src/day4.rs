use std::fs::read_to_string;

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

fn test_program_len(barcode: &[u8], len: usize) -> Option<Vec<u8>> {
    assert!(len > 0);
    assert!(len <= barcode.len());
    let mut program: Vec<u8> = vec![];
    for i in 0..len {
        let mut testchar = barcode[i];
        for char in barcode[i..].iter().step_by(len) {
            if testchar == b'?' {
                testchar = *char;
            }
            if *char == b'?' || *char == testchar {
                continue
            }
            else {
                return None;
            }

        }
        program.push(if testchar == b'?' {b'r'} else {testchar});
    }
    Some(program)
}

/// finds the minimum program that can be used to print the barcode using
fn min_program(barcode: &[u8]) -> Vec<u8> {
    for i in 1..barcode.len() + 1 {
        if let Some(program) = test_program_len(barcode, i) {
            return program;
        }
    }
    panic!("Did not find program for barcode=={}", barcode.escape_ascii());
}

pub fn day4() {
    assert!(min_program(b"rgbrgbrgbr") == b"rgb");
    assert!(barcode_matches(b"?rv", b"vr"));
    assert!(min_program(b"?rv") == b"vr");
    assert!(min_program(b"o??v???y").len() == 5);
    assert!(min_program(b"??bg?v??").len() == 4);
    assert!(min_program(b"??b?????").len() == 1);
    let input = read_to_string("day4/input.txt").unwrap();

    let answer: usize = input.lines().map(|x| min_program(x.as_bytes()).len()).sum();
    println!("Day 4 part 1: {answer}");
}
