pub fn parse_forest_string(input: &str) -> Vec<Vec<bool>> {
    let rows = input.split("\n");

    rows.map(|row| {
        row.trim()
            .chars()
            .map(|x| match x {
                '#' => true,
                '.' => false,
                _ => panic!("Unknown character {x}"),
            })
            .collect()
    })
    .collect()
}

pub fn num_squares(input: Vec<Vec<bool>>) -> usize {
    let mut total = 0;

    for (i, row) in input.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            if !value {
                continue;
            }

            for n in 1..((row.len() - j).min(input.len() - i)) {
                if input[i][j + n] && input[i + n][j] && input[i + n][j + n] {
                    total += 1;
                }
            }
        }
    }

    total
}

pub fn num_squares_rot(input: Vec<Vec<bool>>) -> usize {
    let mut total = 0;

    for (i, row) in input.iter().enumerate() {
        for (j, _) in row.iter().enumerate() {
            for size in 1..((row.len() - j).min(input.len() - i)) {
                for rot in 0..size {
                    if input[i][j + rot]
                        && input[i + rot][j + size]
                        && input[i + size - rot][j]
                        && input[i + size][j + size - rot]
                    {
                        total += 1;
                    }
                }
            }
        }
    }

    total
}

#[cfg(test)]
mod test {
    use crate::day3::{num_squares, num_squares_rot, parse_forest_string};

    #[test]
    fn test1() {
        let input = "#...#
        .....
        .....
        .....
        #...#";

        assert_eq!(num_squares(parse_forest_string(input)), 1);
    }

    #[test]
    fn test2() {
        let input = "#..#
        .##.
        .##.
        #..#";

        assert_eq!(num_squares(parse_forest_string(input)), 2);
    }

    #[test]
    fn test5() {
        let input = "#.#.#
        .....
        #.#.#
        .....
        #.#.#";

        assert_eq!(num_squares(parse_forest_string(input)), 5);
    }

    #[test]
    fn test30() {
        let input = "#####
        #####
        #####
        #####
        #####";

        assert_eq!(num_squares(parse_forest_string(input)), 30);
    }

    #[test]
    fn testrot5() {
        let input = "#.###
        .##.#
        ##.##
        .#.#.
        .##.#";

        assert_eq!(num_squares_rot(parse_forest_string(input)), 5);
    }

    #[test]
    fn testrot196() {
        let input = "#######
        #######
        #######
        #######
        #######
        #######
        #######";

        assert_eq!(num_squares_rot(parse_forest_string(input)), 196);
    }
}
