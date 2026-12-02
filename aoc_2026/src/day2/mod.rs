#[aoc_generator(day2)]
pub fn input_program(input: &str) -> Vec<u32> {
    input
        .chars()
        .filter_map(|c| match c {
            'r' => Some(0),
            'o' => Some(1),
            'y' => Some(2),
            'g' => Some(3),
            'b' => Some(4),
            'v' => Some(5),
            _ => None,
        })
        .collect()
}

#[aoc(day2, part1)]
pub fn part1(input: &Vec<u32>) -> u32 {
    let mut steps = 0u32;

    for &instruction in input {
        let current_color = steps % 6;
        if current_color < instruction {
            // the next color is in the current block
            steps += instruction - current_color;
        } else {
            // the next color is in the next block
            steps += 6 - (current_color - instruction);
        }
    }

    steps
}

fn rearrange(input: &Vec<u32>) -> Vec<u32> {
    let mut rearranged = Vec::with_capacity(input.len());

    // collect the frequencies of each color
    let mut freqs = input.iter().fold([0_usize; 6], |mut freqs, instr| {
        freqs[*instr as usize] += 1;
        freqs
    });

    let mut current_color = 0u32;
    for _ in 0..input.len() {
        // start looking from the furthest distance
        for distance in (1..=6).rev() {
            // find the color at the given distance from the current color
            let color = (current_color + distance) % 6;

            // if there are no more of this color,
            // continue to the next one
            if freqs[color as usize] <= 0 {
                continue;
            }

            // if we found a color, decrement its frequency and
            // set it as the current color
            freqs[color as usize] -= 1;
            current_color = color;
            break;
        }

        rearranged.push(current_color);
    }

    rearranged
}

#[aoc(day2, part2)]
pub fn part2(input: &Vec<u32>) -> u32 {
    let rearranged = rearrange(input);
    part1(&rearranged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_a() {
        let program = input_program("obbvb");
        let steps = part1(&program);
        assert_eq!(steps, 16);
    }

    #[test]
    fn test_part1_b() {
        let program = input_program("roygbv");
        let steps = part1(&program);
        assert_eq!(steps, 11);
    }

    #[test]
    fn test_part1_c() {
        let program = input_program("vbgyor");
        let steps = part1(&program);
        assert_eq!(steps, 30);
    }

    #[test]
    fn test_part1_d() {
        let program = input_program("vvvvvv");
        let steps = part1(&program);
        assert_eq!(steps, 35);
    }

    #[test]
    fn test_part2_a() {
        let program = input_program("rybryb");

        let rearranged = rearrange(&program);
        assert_eq!(rearranged, vec![0, 0, 4, 4, 2, 2]);

        let steps = part2(&program);
        assert_eq!(steps, 32);
    }

    #[test]
    fn test_part2_b() {
        let program = input_program("vrvbvg");

        let rearranged = rearrange(&program);
        assert_eq!(rearranged, vec![0, 5, 5, 5, 4, 3]);

        let steps = part2(&program);
        assert_eq!(steps, 33);
    }

    #[test]
    fn test_part2_c() {
        let program = input_program("groovyyoyo");
        let steps = part2(&program);
        assert_eq!(steps, 55);
    }

    #[test]
    fn test_part2_d() {
        let program = input_program("roygbvroygbvroygbv");
        let steps = part2(&program);
        assert_eq!(steps, 103);
    }
}
