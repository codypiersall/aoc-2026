use aoc;
use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    #[arg(default_value_t = 0)]
    day: usize,
}

fn main() {
    let args = Args::parse();
    let fns = vec![
        aoc::day1,
        aoc::day2,
        aoc::day3,
        aoc::day4,
        aoc::day5,
        aoc::day6,
        aoc::day7,
        aoc::day8,
        aoc::day9,
    ];
    if args.day > fns.len() {
        eprintln!("Bad day");
        return;
    }
    if args.day == 0 {
        for func in &fns {
            func();
        }
        return;
    }
    fns[args.day - 1]();
}
