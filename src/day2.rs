use std::fs::read_to_string;

use std::collections::HashMap;
fn day2_letter_distance() -> HashMap<(char, char), i32> {
    let letters = "roygbv";
    let mut map = HashMap::new();
    for (i1, l1) in letters.char_indices() {
        for (i2, l2) in letters.char_indices() {
            let mut distance: i32 = (i2 as i32) - (i1 as i32);
            if distance <= 0 {
                distance = distance + letters.len() as i32;
            }
            map.insert((l1, l2), distance);
        }
    }
    map
}

pub fn day2() {
    let letters = read_to_string("day2/input.txt").unwrap();
    let letters = "r".to_owned() + letters.trim();
    let letters: Vec<char> = letters.chars().collect();
    let distance_map = day2_letter_distance();
    let distance: i32 = letters.windows(2).map(|x| distance_map.get(&(x[0], x[1])).unwrap()).sum();
    println!("day 2 part 1: {distance:}");
    // part 2 is just math; we always go in steps of 6, except when we run out of one letter and
    // then we go down to 5.
    //
    // The general solution is pretty easy too but I don't want to do it
    let max_distance = (letters.len() - 1) * 6 - 5;
    println!("day 2 part 2: {max_distance:}");
}
