#[aoc_generator(day1)]
pub fn input_lists(input: &str) -> (Vec<u32>, Vec<u32>) {
    let mut list_a = Vec::new();
    let mut list_b = Vec::new();

    for line in input.lines() {
        let (left, right) = line.split_once(char::is_whitespace).unwrap();

        list_a.push(left.trim().parse().unwrap());
        list_b.push(right.trim().parse().unwrap());
    }

    (list_a, list_b)
}

#[aoc(day1, part1)]
pub fn part1(input: &(Vec<u32>, Vec<u32>)) -> u32 {
    let (mut list_a, mut list_b) = input.clone();

    list_a.sort();
    list_b.sort();

    list_a.iter().zip(list_b).map(|(a, b)| a.abs_diff(b)).sum()
}

#[aoc(day1, part2)]
pub fn part2(input: &(Vec<u32>, Vec<u32>)) -> u32 {
    let (list_a, list_b) = input;

    list_a
        .iter()
        .map(|val| {
            // count number of occurences of val in list_b
            let count = list_b.iter().filter(|&x| x == val).count() as u32;
            val * count
        })
        .sum()
}
