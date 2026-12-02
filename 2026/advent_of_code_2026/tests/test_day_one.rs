#[cfg(test)]
mod test_day_one{
    use advent_of_code_2026::days::day_one;

    #[test]
    fn it_should_identify_most_common_numbers_in_list() {
        let result = day_one("./tests/fixtures/day_one.txt", true);
        assert_eq!(result, 186276);
    }

    #[test]
    fn it_should_identify_least_common_numbers_in_list() {
        let result = day_one("./tests/fixtures/day_one.txt", false);
        assert_eq!(result, 193050);
    }
}