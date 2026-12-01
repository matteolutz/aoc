type Report = Vec<i32>;

#[aoc_generator(day2)]
pub fn input_unusual_data(input: &str) -> Vec<Report> {
    input
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|num| num.parse().unwrap())
                .collect()
        })
        .collect()
}

#[aoc(day2, part1)]
pub fn part1(input: &Vec<Report>) -> u32 {
    input.iter().fold(0, |acc, report| {
        let diffs: Vec<i32> = report.windows(2).map(|w| w[1] - w[0]).collect();

        if diffs.iter().any(|val| val.abs() > 3) {
            return acc;
        }

        let sign = diffs.first().unwrap().signum();
        if !diffs.iter().all(|val| val.signum() == sign) {
            return acc;
        }

        acc + 1
    })
}

fn get_report_permutations(report: &Report) -> Vec<Report> {
    let mut permutations: Vec<Report> = Vec::new();

    permutations.push(report.clone());

    for i in 0..report.len() {
        let mut new_report = report.clone();
        new_report.remove(i);
        permutations.push(new_report);
    }

    permutations
}

#[aoc(day2, part2)]
pub fn part2(input: &Vec<Report>) -> u32 {
    input.iter().fold(0, |acc, report| {
        if get_report_permutations(report).iter().any(|perm| {
            let diffs: Vec<i32> = perm.windows(2).map(|w| w[1] - w[0]).collect();

            if diffs.iter().any(|val| val.abs() > 3) {
                return false;
            }

            let sign = diffs.first().unwrap().signum();
            if !diffs.iter().all(|val| val.signum() == sign) {
                return false;
            }

            true
        }) {
            acc + 1
        } else {
            acc
        }
    })
}

#[cfg(test)]
mod tests {
    #[test]
    pub fn test_part1() {
        assert_eq!(
            super::part1(&super::input_unusual_data(
                "7 6 4 2 1
        1 2 7 8 9
        9 7 6 2 1
        1 3 2 4 5
        8 6 4 4 1
        1 3 6 7 9"
            )),
            2
        )
    }

    #[test]
    pub fn test_part2() {
        assert_eq!(
            super::part2(&super::input_unusual_data(
                "7 6 4 2 1
        1 2 7 8 9
        9 7 6 2 1
        1 3 2 4 5
        8 6 4 4 1
        1 3 6 7 9"
            )),
            4
        )
    }
}
