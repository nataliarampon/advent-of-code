use std::collections::HashMap;
use crate::{file::read_file, utils::get_frequency_dict};

pub fn day_one(file_name: &str, is_part_one: bool) -> i32 {
    let id_list: Vec<i32> = read_file(String::from(file_name))
        .split_whitespace()
        .map(|id| id.parse::<i32>().expect("Not a valid number"))
        .collect();

    let frequency: HashMap<i32, i32> = get_frequency_dict(id_list);

    let mut sorted_freq = frequency.iter().collect::<Vec<_>>();
    sorted_freq.sort_by_key(|&(_key, value)| if is_part_one { *value } else { -value });
    let result = sorted_freq.pop().unwrap().0 * sorted_freq.pop().unwrap().0 * sorted_freq.pop().unwrap().0;
    return result;
}

pub fn day_two(instruction: &str, is_part_one: bool) -> i32 {
    const MAP: &str = "roygbv";

    fn calculate_step_distance(command: char, current_position: char) -> i32 {
        let position_map: HashMap<char, i32> = HashMap::from([
            ('r', 1),
            ('o', 2),
            ('y', 3),
            ('g', 4),
            ('b', 5),
            ('v', 6)
        ]);

        let mut step = position_map[&command] - position_map[&current_position];
        step = if step > 0 {step} else {step + MAP.len() as i32};
        return step;
    }

    let mut steps = 0;
    let mut current_position = 'r';

    if is_part_one {
        for command in instruction.chars() {
            steps += calculate_step_distance(command, current_position);
            current_position = command;
        }
    } else {
        let frequency = get_frequency_dict(instruction.chars().collect());
        let mut sorted_frequency = frequency.iter().collect::<Vec<_>>();
        while sorted_frequency.len() > 0 {
            sorted_frequency.sort_by_key(|&(command, _freq)| calculate_step_distance(*command, current_position));
            let largest_distance_command = sorted_frequency.pop().unwrap();
            steps += calculate_step_distance(*largest_distance_command.0, current_position) + (largest_distance_command.1 - 1) * MAP.len() as i32; 
            current_position = *largest_distance_command.0;
        }
    }
    
    return steps;
}