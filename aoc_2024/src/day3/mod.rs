use regex::Regex;

type MulInstruction = (u32, u32, bool);

#[aoc_generator(day3)]
pub fn input_program(input: &str) -> Vec<MulInstruction> {
    let mut instructions: Vec<MulInstruction> = Vec::new();

    let do_regex = Regex::new("do\\(\\)").unwrap();
    let dont_regex = Regex::new("don\\'t\\(\\)").unwrap();

    let mut dont_regions: Vec<&str> = dont_regex.split(input).collect();

    let mul_regex = Regex::new("mul\\(([0-9]{1,3}),([0-9]{1,3})\\)").unwrap();

    instructions.extend(
        mul_regex
            .captures_iter(dont_regions[0])
            .map(|cap| {
                let a = cap[1].parse().unwrap();
                let b = cap[2].parse().unwrap();
                (a, b, true)
            })
            .collect::<Vec<MulInstruction>>(),
    );

    dont_regions.remove(0);
    for region in dont_regions {
        let mut do_regions = do_regex.split(region).collect::<Vec<&str>>();

        instructions.extend(
            mul_regex
                .captures_iter(do_regions[0])
                .map(|cap| {
                    let a = cap[1].parse().unwrap();
                    let b = cap[2].parse().unwrap();
                    (a, b, false)
                })
                .collect::<Vec<MulInstruction>>(),
        );

        do_regions.remove(0);
        for region in do_regions {
            instructions.extend(
                mul_regex
                    .captures_iter(region)
                    .map(|cap| {
                        let a = cap[1].parse().unwrap();
                        let b = cap[2].parse().unwrap();
                        (a, b, true)
                    })
                    .collect::<Vec<MulInstruction>>(),
            );
        }
    }

    instructions
}

#[aoc(day3, part1)]
pub fn part1(input: &Vec<MulInstruction>) -> u32 {
    input.iter().map(|(a, b, _)| a * b).sum()
}

#[aoc(day3, part2)]
pub fn part2(input: &Vec<MulInstruction>) -> u32 {
    input
        .iter()
        .map(|(a, b, enabled)| if *enabled { a * b } else { 0 })
        .sum()
}

#[cfg(test)]
mod tests {
    #[test]
    pub fn test_part1() {
        assert_eq!(
            super::part1(&super::input_program(
                "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))"
            )),
            161
        )
    }

    #[test]
    pub fn test_part2() {
        assert_eq!(
            super::part2(&super::input_program(
                "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))"
            )),
            48
        )
    }
}
