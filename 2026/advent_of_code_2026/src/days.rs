use std::collections::HashMap;
use crate::file::read_file;

pub fn day_one(file_name: &str, is_part_one: bool) -> i32 {
    println!("Day 1");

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