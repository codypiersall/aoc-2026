use std::collections::HashMap;
use std::error::Error;
use std::fs::read_to_string;


pub fn day1() -> Result<(), Box<dyn Error>> {
    let nums: Vec<i32> = read_to_string("day1/input.txt")
        .unwrap()
        .lines()
        .map(|x| x.parse::<i32>().unwrap())
        .collect();
    let mut counter = HashMap::<i32, u64>::new();
    for num in &nums {
        if counter.contains_key(num) {
            *counter.get_mut(num).unwrap() += 1;
        } else {
            counter.insert(*num, 1);
        }
    }
    let mut freq: Vec<(u64, i32)> = counter.into_iter().map(|(k, v)| (v, k)).collect();
    freq.sort();
    let nums: Vec<i32> = freq.into_iter().map(|(_, v)| v).collect();
    let product: i32 = nums[nums.len() - 3..].iter().product();
    let product2: i32 = nums[..3].iter().product();
    println!("answer 1 = {product}");
    println!("answer 2 = {product2}");

    Ok(())
}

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

fn day2() -> Result<(), Box<dyn Error>> {
    let letters = read_to_string("day2/input.txt").unwrap();
    let letters = "r".to_owned() + letters.trim();
    let letters: Vec<char> = letters.chars().collect();
    let distance_map = day2_letter_distance();
    let distance: i32 = letters.windows(2).map(|x| distance_map.get(&(x[0], x[1])).unwrap()).sum();
    println!("distance: {distance:}");
    // part 2 is just math; we always go in steps of 6, except when we run out of one letter and
    // then we go down to 5.
    //
    // The general solution is pretty easy too but I don't want to do it
    let max_distance = (letters.len() - 1) * 6 - 5;
    println!("max_distance: {max_distance:}");
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    day2()
}
