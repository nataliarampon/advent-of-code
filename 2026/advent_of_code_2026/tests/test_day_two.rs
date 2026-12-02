#[cfg(test)]
mod test_day_two {
    use advent_of_code_2026::days::day_two;

    #[test]
    fn it_should_give_steps_for_a_given_command() {
        let result = day_two("roygbv", true);
        assert_eq!(result, 11);

        let result = day_two("vbgyor", true);
        assert_eq!(result, 30);

        let result = day_two("vvvvvv", true);
        assert_eq!(result, 35);
    }

    #[test]
    fn it_should_give_steps_for_a_rearrenged_command() {
        let result = day_two("rybryb", false);
        assert_eq!(result, 32);

        let result = day_two("vrvbvg", false);
        assert_eq!(result, 33);

        let result = day_two("groovyyoyo", false);
        assert_eq!(result, 55);

        let result = day_two("roygbvroygbvroygbv", false);
        assert_eq!(result, 103);
    }
}