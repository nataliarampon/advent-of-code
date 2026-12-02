use advent_of_code_2026::days::*;

mod file;
mod days;

fn main() {
    println!("Advent of Code 2026");
    println!("Result of Day 1 Part 1: {}", day_one("./src/input/day_one.txt", true));
    println!("Result of Day 1 Part 2: {}", day_one("./src/input/day_one.txt", false));
}
