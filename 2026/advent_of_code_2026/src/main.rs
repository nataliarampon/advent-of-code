use advent_of_code_2026::days::*;
use advent_of_code_2026::file::read_file;

mod file;
mod days;
mod utils;

fn main() {
    println!("Advent of Code 2026");
    
    println!("Result of Day 1 Part 1: {}", day_one("./src/input/day_one.txt", true));
    println!("Result of Day 1 Part 2: {}", day_one("./src/input/day_one.txt", false));
    println!("\n");

    let robot_instruction = read_file(String::from("./src/input/day_two.txt"));
    println!("Result of Day 2 Part 1: {}", day_two(&robot_instruction, true));
    println!("Result of Day 2 Part 2: {}", day_two(&robot_instruction, false));
}
