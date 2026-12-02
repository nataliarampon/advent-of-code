#[cfg(test)]
mod test_day_one{
    use advent_of_code_2026::days::day_two;

    #[test]
    fn it_should_give_steps_for_a_given_command() {
        let result = day_two("roygbv");
        assert_eq!(result, 11);

        let result = day_two("vbgyor");
        assert_eq!(result, 30);

        let result = day_two("vvvvvv");
        assert_eq!(result, 35);
    }
}