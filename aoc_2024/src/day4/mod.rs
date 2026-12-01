type WordSearch = Vec<Vec<char>>;

#[aoc_generator(day4)]
pub fn input_word_search(input: &str) -> WordSearch {
    input
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

pub fn check_horizontal(search: &WordSearch, x: usize, y: usize, width: usize) -> u32 {
    let mut found = 0;

    if x + 3 < width {
        if search[y][x] == 'X'
            && search[y][x + 1] == 'M'
            && search[y][x + 2] == 'A'
            && search[y][x + 3] == 'S'
        {
            found += 1;
        }
    }

    if (x as i32) - 3 >= 0 {
        if search[y][x] == 'S'
            && search[y][x - 1] == 'A'
            && search[y][x - 2] == 'M'
            && search[y][x - 3] == 'X'
        {
            found += 1;
        }
    }

    found
}

pub fn check_vertical(search: &WordSearch, x: usize, y: usize, height: usize) -> u32 {
    let mut found = 0;

    if y + 3 < height {
        if search[y][x] == 'X'
            && search[y + 1][x] == 'M'
            && search[y + 2][x] == 'A'
            && search[y + 3][x] == 'S'
        {
            found += 1;
        }
    }

    if (y as i32) - 3 >= 0 {
        if search[y][x] == 'S'
            && search[y - 1][x] == 'A'
            && search[y - 2][x] == 'M'
            && search[y - 3][x] == 'X'
        {
            found += 1;
        }
    }

    found
}

pub fn check_diagonal(search: &WordSearch, x: usize, y: usize, width: usize, height: usize) -> u32 {
    let mut found = 0;

    if x + 3 < width && y + 3 < height {
        if search[y][x] == 'X'
            && search[y + 1][x + 1] == 'M'
            && search[y + 2][x + 2] == 'A'
            && search[y + 3][x + 3] == 'S'
        {
            found += 1;
        }
    }

    if (x as i32) - 3 >= 0 && (y as i32) - 3 >= 0 {
        if search[y][x] == 'S'
            && search[y - 1][x - 1] == 'A'
            && search[y - 2][x - 2] == 'M'
            && search[y - 3][x - 3] == 'X'
        {
            found += 1;
        }
    }

    if x + 3 < width && (y as i32) - 3 >= 0 {
        if search[y][x] == 'X'
            && search[y - 1][x + 1] == 'M'
            && search[y - 2][x + 2] == 'A'
            && search[y - 3][x + 3] == 'S'
        {
            found += 1;
        }
    }

    if (x as i32) - 3 >= 0 && y + 3 < height {
        if search[y][x] == 'S'
            && search[y + 1][x - 1] == 'A'
            && search[y + 2][x - 2] == 'M'
            && search[y + 3][x - 3] == 'X'
        {
            found += 1;
        }
    }

    found
}

#[aoc(day4, part1)]
pub fn part1(input: &WordSearch) -> u32 {
    let width = input[0].len();
    let height = input.len();

    let mut found = 0;

    for y in 0..input.len() {
        for x in 0..input[y].len() {
            found += check_horizontal(input, x, y, width)
                + check_vertical(input, x, y, height)
                + check_diagonal(input, x, y, width, height);
        }
    }

    found
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_part1() {
        assert_eq!(
            super::part1(&super::input_word_search(
                "MMMSXXMASM
                MSAMXMSMSA
                AMXSXMAAMM
                MSAMASMSMX
                XMASAMXAMM
                XXAMMXXAMA
                SMSMSASXSS
                SAXAMASAAA
                MAMMMXMMMM
                MXMXAXMASX"
            )),
            18
        );
    }
}
