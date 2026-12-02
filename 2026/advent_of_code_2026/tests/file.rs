#[cfg(test)]
mod file_tests {
    use advent_of_code_2026::file::read_file;

    #[test]
    fn it_should_read_contents_of_file() {
        let file_name = String::from("tests/fixtures/day_one.txt");
        let file_content = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let result = read_file(file_name);
        assert_eq!(result, file_content);
    }
}