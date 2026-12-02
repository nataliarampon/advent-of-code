use std::collections::HashMap;
use std::hash::Hash;

pub fn get_frequency_dict<T>(vector: Vec<T>) -> HashMap<T, i32>
where T: Eq + Hash {
    let mut frequency: HashMap<T, i32> = HashMap::new();

    for elem in vector {
        let current = frequency.get(&elem).unwrap_or(&0);
        frequency.insert(elem, current + 1);
    }

    return frequency;
}