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
