use std::collections::HashMap;
use std::fs::read_to_string;

pub fn day1() {
    let nums: Vec<i32> = read_to_string("input/day1.txt")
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
    println!("day 1 part 1 = {product}");
    println!("day 1 part 2 = {product2}");
}
