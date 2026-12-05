use std::fs::read_to_string;

use std::cmp::min;

pub fn day3() {
    let str = read_to_string("day3/input.txt").unwrap();
    let tree = b'#';
    let lines: Vec<Vec<bool>> = str
        .lines()
        .map(|x| {
            x.as_bytes()
                .into_iter()
                .map(|b| if *b == tree { true } else { false })
                .collect()
        })
        .collect();
    // test every possible combo for squares, starting in top-left corner, down to bottom-right
    // corner
    let mut numsquares = 0;
    for top in 0..lines.len() {
        for left in 0..lines[0].len() {
            if !lines[top][left] {
                continue;
            }
            let maxoffset = min(lines.len() - top, lines[0].len() - left);
            for offset in 1..maxoffset {
                let right = left + offset;
                let bottom = top + offset;
                if lines[top][right] && lines[bottom][right] && lines[bottom][left] {
                    numsquares += 1;
                }
            }
        }
    }

    println!("Day 3 part 1: {numsquares}");
}
