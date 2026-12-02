use std::fs::read_to_string;

pub fn read_file(file_path: String) -> String {
    let content = read_to_string(file_path)
        .expect("Should have been able to read file");
    return content;
}

