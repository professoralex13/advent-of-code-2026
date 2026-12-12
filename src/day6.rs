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

    let mut visited = HashSet::new();

    let mut grid = vec![vec![0; width]; width];

    let mut dx: isize = 1;
    let mut dy: isize = 0;

    let mut next = input
        .iter()
        .min_by_key(|(key, neighbours)| (neighbours.len(), **key))
        .map(|(key, _)| (key, 0, 0));

    while let Some((&key, cx, cy)) = next.take() {
        visited.insert(key);

        grid[cy][cx] = key;

        let remaining_neighbours: Vec<_> = input
            .get(&key)
            .unwrap()
            .into_iter()
            .filter(|key| !visited.contains(key))
            .collect();

        if remaining_neighbours.len() <= 1 {
            (dx, dy) = (-dy, dx);
        }

        let next_x = cx.strict_add_signed(dx);
        let next_y = cy.strict_add_signed(dy);

        let next_key = if cx == 0 || cx == width - 1 || cy == 0 || cy == width - 1 {
            remaining_neighbours
                .into_iter()
                .min_by_key(|key| (input.get(key).unwrap().len(), *key))
        } else {
            remaining_neighbours.into_iter().find(|neighbour| {
                input
                    .get(neighbour)
                    .unwrap()
                    .contains(&grid[next_y.strict_add_signed(-dx)][next_x.strict_add_signed(dy)])
            })
        };

        next = next_key.map(|key| (key, next_x, next_y));
    }

    grid
}

// (key, x, y)
#[time]
pub fn pin_grid(
    input: Vec<Vec<usize>>,
    pins: [(usize, usize, usize); 3],
    target: usize,
) -> (usize, usize) {
    // Two transformation: transposition, and rotation

    let mut original_locations = HashMap::new();

    let width = input.len();

    for i in 0..width {
        for j in 0..width {
            original_locations.insert(input[i][j], (j, i));
        }
    }

    let expected_vectors = pins
        .into_iter()
        .sorted()
        .array_combinations()
        .map(|[(key1, x1, y1), (key2, x2, y2)]| {
            (
                (key1, key2),
                (x2 as isize - x1 as isize, y2 as isize - y1 as isize),
            )
        })
        .collect::<HashMap<_, _>>();

    let actual_vectors = expected_vectors
        .keys()
        .map(|&(key1, key2)| {
            let &(x1, y1) = original_locations.get(&key1).unwrap();
            let &(x2, y2) = original_locations.get(&key2).unwrap();

            (
                (key1, key2),
                (x2 as isize - x1 as isize, y2 as isize - y1 as isize),
            )
        })
        .collect::<HashMap<_, _>>();

    let transform = |transpose: bool, rot: usize, (mut x, mut y): (isize, isize)| {
        if transpose {
            (x, y) = (y, x)
        }

        for _ in 0..rot {
            (x, y) = (-y, x);
        }

        (x, y)
    };

    let (valid_tranpose, valid_rot) = [true, false]
        .into_iter()
        .cartesian_product(0..4)
        .find(|&(transpose, rot)| {
            expected_vectors.iter().all(|(key, &exp_vec)| {
                let &act_vec = actual_vectors.get(key).unwrap();

                transform(transpose, rot, act_vec) == exp_vec
            })
        })
        .unwrap();

    let &(target_x, target_y) = original_locations.get(&target).unwrap();

    let (actual_x, actual_y) = transform(
        valid_tranpose,
        valid_rot,
        (target_x as isize, target_y as isize),
    );

    let (_, target_pin1x, target_pin1y) = pins[0];

    let &(original_pin1x, original_pin1y) = original_locations.get(&pins[0].0).unwrap();

    let (transformed_pin1x, transformed_pin1y) = transform(
        valid_tranpose,
        valid_rot,
        (original_pin1x as isize, original_pin1y as isize),
    );

    let (offset_x, offsets_y) = (
        target_pin1x as isize - transformed_pin1x,
        target_pin1y as isize - transformed_pin1y,
    );

    (
        (actual_x + offset_x) as usize,
        (actual_y + offsets_y) as usize,
    )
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
