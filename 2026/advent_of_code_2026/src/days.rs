use std::collections::HashMap;
use crate::file::read_file;

pub fn day_one(file_name: &str, is_part_one: bool) -> i32 {
    let mut frequency: HashMap<i32, i32> = HashMap::new();

    let id_list: Vec<i32> = read_file(String::from(file_name))
        .split_whitespace()
        .map(|id| id.parse::<i32>().expect("Not a valid number"))
        .collect();

    for id in id_list {
        let current = frequency.get(&id).unwrap_or(&0);
        frequency.insert(id, current + 1);
    }

    let mut sorted_freq = frequency.iter().collect::<Vec<_>>();
    sorted_freq.sort_by_key(|&(_key, value)| if is_part_one { *value } else { -value });
    let result = sorted_freq.pop().unwrap().0 * sorted_freq.pop().unwrap().0 * sorted_freq.pop().unwrap().0;
    return result;
}

pub fn day_two(instruction: &str) -> i32 {
    let MAP = "roygbv";
    let POSITION_MAP: HashMap<char, i32> = HashMap::from([
        ('r', 1),
        ('o', 2),
        ('y', 3),
        ('g', 4),
        ('b', 5),
        ('v', 6)
    ]);
    let mut steps = 0;
    let mut current_position = 'r';

    for command in instruction.chars() {
        let step = POSITION_MAP[&command] - POSITION_MAP[&current_position];
        steps += if step > 0 {step} else {step + MAP.len() as i32};
        current_position = command;
    }
    return steps;
}