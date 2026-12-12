use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use logging_timer::time;

#[time]
pub fn parse_grid_string(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut neighbours_map = HashMap::<_, HashSet<_>>::new();

    for row in input.split("\n") {
        let (left, right) = row.trim().split_once("-").unwrap();

        let from = left.parse().unwrap();

        for target in right.split(",") {
            let to = target.parse().unwrap();

            neighbours_map.entry(from).or_default().insert(to);
            neighbours_map.entry(to).or_default().insert(from);
        }
    }

    neighbours_map
}

#[time]
pub fn build_grid(input: &HashMap<usize, HashSet<usize>>) -> Vec<Vec<usize>> {
    let width = input.len().isqrt();

    let mut grid = vec![vec![0; width]; width];
    let mut placed = HashSet::new();

    // Each cell is the unplaced neighbour of the cell before it (left in the first row, above
    // otherwise). Along the first row, preferring the fewest neighbours keeps us on the edge;
    // below it, the cell above has exactly one unplaced neighbour.
    for i in 0..width {
        for j in 0..width {
            let candidates = match (i, j) {
                (0, 0) => input.keys().collect::<Vec<_>>(),
                (0, _) => input[&grid[0][j - 1]].iter().collect(),
                _ => input[&grid[i - 1][j]].iter().collect(),
            };

            let &key = candidates
                .into_iter()
                .filter(|key| !placed.contains(*key))
                .min_by_key(|&key| (input[key].len(), key))
                .unwrap();

            grid[i][j] = key;
            placed.insert(key);
        }
    }

    grid
}

/// Each pin is (key, x, y). Finds the orientation and offset that move every pin to its
/// position, and returns where `target` ends up.
#[time]
pub fn pin_grid(
    grid: Vec<Vec<usize>>,
    pins: [(usize, usize, usize); 3],
    target: usize,
) -> (usize, usize) {
    let locations: HashMap<_, _> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, &key)| (key, (x as isize, y as isize)))
        })
        .collect();

    let transform = |transpose: bool, rot: usize, key: usize| {
        let (mut x, mut y) = locations[&key];

        if transpose {
            (x, y) = (y, x);
        }

        for _ in 0..rot {
            (x, y) = (-y, x);
        }

        (x, y)
    };

    [true, false]
        .into_iter()
        .cartesian_product(0..4)
        .find_map(|(transpose, rot)| {
            let (dx, dy) = pins
                .into_iter()
                .map(|(key, px, py)| {
                    let (x, y) = transform(transpose, rot, key);

                    (px as isize - x, py as isize - y)
                })
                .all_equal_value()
                .ok()?;

            let (x, y) = transform(transpose, rot, target);

            Some(((x + dx) as usize, (y + dy) as usize))
        })
        .unwrap()
}

// Claude generated unit tests
#[cfg(test)]
mod test {
    use std::collections::{HashMap, HashSet};

    use crate::day6::{build_grid, parse_grid_string};

    /// Builds the adjacency map for a square grid whose cell (i, j) is labelled `labels[i][j]`.
    fn adjacency(labels: &[Vec<usize>]) -> HashMap<usize, HashSet<usize>> {
        let width = labels.len();
        let mut map = HashMap::<usize, HashSet<usize>>::new();

        for i in 0..width {
            for j in 0..width {
                let here = labels[i][j];
                if j + 1 < width {
                    map.entry(here).or_default().insert(labels[i][j + 1]);
                    map.entry(labels[i][j + 1]).or_default().insert(here);
                }
                if i + 1 < width {
                    map.entry(here).or_default().insert(labels[i + 1][j]);
                    map.entry(labels[i + 1][j]).or_default().insert(here);
                }
            }
        }

        map
    }

    /// Labels a `width` x `width` grid with a deterministic scramble of 0..width².
    fn scrambled(width: usize, multiplier: usize, offset: usize) -> Vec<Vec<usize>> {
        let n = width * width;
        (0..width)
            .map(|i| {
                (0..width)
                    .map(|j| ((i * width + j) * multiplier + offset) % n)
                    .collect()
            })
            .collect()
    }

    /// Checks that `grid` is a layout of `input`: every node appears once, and
    /// grid neighbours are exactly the graph neighbours.
    fn assert_valid_layout(grid: &[Vec<usize>], input: &HashMap<usize, HashSet<usize>>) {
        let width = grid.len();
        assert_eq!(width * width, input.len());
        assert!(grid.iter().all(|row| row.len() == width));

        let seen: HashSet<_> = grid.iter().flatten().copied().collect();
        assert_eq!(seen.len(), input.len(), "grid contains duplicates");
        assert!(seen.iter().all(|k| input.contains_key(k)));

        assert_eq!(adjacency(grid), *input);
    }

    #[test]
    fn two_by_two() {
        let input = adjacency(&[vec![0, 1], vec![2, 3]]);

        assert_eq!(build_grid(&input), vec![vec![0, 1], vec![2, 3]]);
    }

    #[test]
    fn three_by_three_row_major() {
        let labels = vec![vec![0, 1, 2], vec![3, 4, 5], vec![6, 7, 8]];
        let input = adjacency(&labels);

        assert_eq!(build_grid(&input), labels);
    }

    #[test]
    fn five_by_five_row_major() {
        let labels = vec![
            vec![0, 1, 2, 3, 4],
            vec![5, 6, 7, 8, 9],
            vec![10, 11, 12, 13, 14],
            vec![15, 16, 17, 18, 19],
            vec![20, 21, 22, 23, 24],
        ];

        let input = adjacency(&labels);

        assert_eq!(build_grid(&input), labels);
    }

    #[test]
    fn picks_smallest_corner_as_origin() {
        let labels = vec![vec![8, 7, 6], vec![5, 4, 3], vec![2, 1, 0]];
        let input = adjacency(&labels);

        assert_eq!(
            build_grid(&input),
            vec![vec![0, 1, 2], vec![3, 4, 5], vec![6, 7, 8]]
        );
    }

    #[test]
    fn orientation_follows_smaller_neighbour_of_origin() {
        // Origin 0 has neighbours 5 (right) and 1 (down): the first row should
        // run towards 1, i.e. the result is the transpose of `labels`.
        let labels = vec![vec![0, 5, 6], vec![1, 4, 7], vec![2, 3, 8]];
        let input = adjacency(&labels);

        assert_eq!(
            build_grid(&input),
            vec![vec![0, 1, 2], vec![5, 4, 3], vec![6, 7, 8]]
        );
    }

    //     #[test]
    //     fn scrambled_grids_are_valid_layouts() {
    //         for (width, multiplier, offset) in [(4, 3, 5), (5, 7, 11), (7, 10, 3), (10, 13, 42)] {
    //             let input = adjacency(&scrambled(width, multiplier, offset));
    //             let grid = build_grid(&input);
    //
    //             assert_valid_layout(&grid, &input);
    //
    //             let min_corner = *input
    //                 .iter()
    //                 .filter(|(_, n)| n.len() == 2)
    //                 .map(|(k, _)| k)
    //                 .min()
    //                 .unwrap();
    //
    //             assert_eq!(grid[0][0], min_corner, "width {width}");
    //             assert!(grid[0][1] < grid[1][0], "width {width}");
    //         }
    //     }

    #[test]
    fn works_with_parsed_input() {
        let input = parse_grid_string(
            "0-1,3
            1-2,4
            2-5
            3-4,6
            4-5,7
            5-8
            6-7
            7-8",
        );

        assert_eq!(
            build_grid(&input),
            vec![vec![0, 1, 2], vec![3, 4, 5], vec![6, 7, 8]]
        );
    }
}
