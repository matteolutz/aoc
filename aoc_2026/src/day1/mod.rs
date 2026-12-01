use std::collections::HashMap;

use itertools::Itertools;

#[aoc_generator(day1)]
pub fn input_freq(input: &str) -> HashMap<u32, usize> {
    input
        .lines()
        .filter_map(|l| l.parse::<u32>().ok())
        .fold(HashMap::new(), |mut freq, id| {
            *freq.entry(id).or_default() += 1;
            freq
        })
}

#[aoc(day1, part1)]
pub fn part1(input: &HashMap<u32, usize>) -> u32 {
    input
        .iter()
        .sorted_by_key(|(_, &freq)| freq)
        .map(|(id, _)| id)
        .rev()
        .take(3)
        .product()
}

#[aoc(day1, part2)]
pub fn part2(input: &HashMap<u32, usize>) -> u32 {
    input
        .iter()
        .sorted_by_key(|(_, &freq)| freq)
        .map(|(id, _)| id)
        .take(3)
        .product()
}

#[cfg(test)]
mod tests {
    use indoc::indoc;

    use super::*;

    const TEST_INPUT: &str = indoc! {"
        57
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
        76
    "};

    #[test]
    fn test_part1() {
        let input = input_freq(TEST_INPUT);
        assert_eq!(part1(&input), 186276);
    }

    #[test]
    fn test_part2() {
        let input = input_freq(TEST_INPUT);
        assert_eq!(part2(&input), 193050);
    }
}
