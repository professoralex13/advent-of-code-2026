use std::{
    collections::{HashMap, HashSet},
    ops::{Add, Neg},
    time::Instant,
};

use itertools::Itertools;
use logging_timer::time;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Coord(isize, isize);

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum TraceType {
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

use Direction::{Down, Left, Right, Up};
use simple_logger::init;

impl Neg for Direction {
    type Output = Self;

    fn neg(self) -> Self::Output {
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}

impl Direction {
    const ALL: [Self; 4] = [Up, Down, Left, Right];

    fn delta(&self) -> (isize, isize) {
        match self {
            Up => (0, -1),
            Down => (0, 1),
            Left => (-1, 0),
            Right => (1, 0),
        }
    }
}

impl Add<Direction> for Coord {
    type Output = Self;

    fn add(self, rhs: Direction) -> Self::Output {
        Self(self.0 + rhs.delta().0, self.1 + rhs.delta().1)
    }
}

impl TraceType {
    const ALL: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    fn adjacent(&self) -> [Direction; 2] {
        match self {
            Self::Vertical => [Up, Down],
            Self::Horizontal => [Left, Right],
            Self::TopLeft => [Down, Right],
            Self::TopRight => [Down, Left],
            Self::BottomLeft => [Up, Right],
            Self::BottomRight => [Up, Left],
        }
    }

    fn from_adjacency(adjacency: [Direction; 2]) -> Option<Self> {
        let check = |x: [Direction; 2]| match x {
            [Up, Down] => Some(Self::Vertical),
            [Left, Right] => Some(Self::Horizontal),
            [Down, Right] => Some(Self::TopLeft),
            [Down, Left] => Some(Self::TopRight),
            [Up, Right] => Some(Self::BottomLeft),
            [Up, Left] => Some(Self::BottomRight),
            _ => None,
        };

        check(adjacency).or(check(adjacency.into_iter().rev().collect_array().unwrap()))
    }

    fn print_time_ms(&self) -> u64 {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::TopLeft => 5,
            Self::TopRight => 7,
            Self::BottomLeft => 11,
            Self::BottomRight => 13,
        }
    }
}

impl TryFrom<char> for TraceType {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::TopLeft,
            '7' => Self::TopRight,
            'J' => Self::BottomRight,
            'L' => Self::BottomLeft,
            x => return Err(x),
        })
    }
}

impl Into<char> for TraceType {
    fn into(self) -> char {
        match self {
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::TopLeft => 'F',
            Self::TopRight => '7',
            Self::BottomRight => 'J',
            Self::BottomLeft => 'L',
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum GridCell {
    Obstruction,
    DamagedTrace,
    Trace(TraceType),
}

impl Into<char> for GridCell {
    fn into(self) -> char {
        match self {
            Self::Obstruction => '#',
            Self::DamagedTrace => '.',
            Self::Trace(x) => x.into(),
        }
    }
}

impl TryFrom<char> for GridCell {
    type Error = char;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '#' => Self::Obstruction,
            '.' => Self::DamagedTrace,
            x => Self::Trace(x.try_into()?),
        })
    }
}

pub fn parse_board(input: &str) -> Vec<Vec<GridCell>> {
    input
        .trim()
        .split("\n")
        .map(|row| row.trim().chars().map(|x| x.try_into().unwrap()).collect())
        .collect()
}

#[time]
pub fn populate_board_definite(mut input: Vec<Vec<GridCell>>) -> Vec<Vec<GridCell>> {
    let mut modified = true;

    let get_cell = |coord: Coord, board: &Vec<Vec<GridCell>>| {
        let Coord(j, i) = coord;

        if i < 0 || i >= board.len() as isize || j < 0 || j >= board[0].len() as isize {
            GridCell::Obstruction
        } else {
            board[i as usize][j as usize]
        }
    };

    while modified {
        modified = false;

        for i in 0..input.len() {
            for j in 0..input[i].len() {
                if input[i][j] != GridCell::DamagedTrace {
                    continue;
                }

                let coord = Coord(j as isize, i as isize);

                let connections = Direction::ALL
                    .into_iter()
                    .filter_map(|direc| {
                        let cell = get_cell(coord + direc, &input);

                        match cell {
                            GridCell::Obstruction => None,
                            GridCell::DamagedTrace => Some((false, direc)),
                            GridCell::Trace(trace) => trace
                                .adjacent()
                                .into_iter()
                                .any(|direc_a| direc_a == -direc)
                                .then_some((true, direc)),
                        }
                    })
                    .collect::<Vec<_>>();

                if connections.len() <= 1 {
                    panic!("invalid cell at {j}/{i}")
                }

                let trace_connections = connections
                    .iter()
                    .filter(|(is_trace, ..)| *is_trace)
                    .copied()
                    .collect::<Vec<_>>();

                for connections in [connections, trace_connections] {
                    // There must be exactly 2 valid total connections, or exactly 2 trace connections
                    if let Some(trace_type) = connections
                        .into_iter()
                        .map(|(_, direc)| direc)
                        .collect_array()
                        .and_then(TraceType::from_adjacency)
                    {
                        input[i][j] = GridCell::Trace(trace_type);

                        modified = true;

                        break;
                    }
                }
            }
        }
    }

    input
}

#[time]
pub fn fill_single_loop(initial_board: Vec<Vec<GridCell>>) -> Vec<Vec<GridCell>> {
    let initial_free = initial_board
        .iter()
        .flat_map(|row| row.iter().filter(|&&x| x == GridCell::DamagedTrace))
        .count();

    let mut queue = vec![(HashMap::new(), Coord(0, 0), Right, initial_free)];

    let mut iterations = 0;

    let get_cell = |coord: Coord, slots: &HashMap<Coord, GridCell>| {
        if let Some(&val) = slots.get(&coord) {
            return val;
        }

        let Coord(j, i) = coord;

        if i < 0
            || i >= initial_board.len() as isize
            || j < 0
            || j >= initial_board[0].len() as isize
        {
            GridCell::Obstruction
        } else {
            initial_board[i as usize][j as usize]
        }
    };

    'outer: while let Some((slots, start_coord, mut direc, count)) = queue.pop() {
        iterations += 1;

        // If every cell is populated, the board is complete
        if count == 0 {
            println!("took {iterations} iterations");

            let mut board = initial_board;

            for (Coord(j, i), item) in slots {
                board[i as usize][j as usize] = item;
            }

            return board;
        }

        let mut coord = start_coord;

        let now = Instant::now();
        // Traverse until an end of a path is reached
        while get_cell(coord + direc, &slots) != GridCell::DamagedTrace {
            coord = coord + direc;

            if coord == start_coord {
                // This solution has resulted in an inner cycle
                continue 'outer;
            }

            let GridCell::Trace(trace) = get_cell(coord, &slots) else {
                panic!("Invalid grid layout")
            };

            direc = trace.adjacent().into_iter().find(|&x| x != -direc).unwrap();
        }

        println!("took {}ns", now.elapsed().as_nanos());
        println!("{coord:?}");
        break;

        // We have now traversed to the end of a path
        // Add to queue all the next possible additions
        for trace in TraceType::ALL {
            if !trace.adjacent().into_iter().contains(&-direc) {
                continue;
            }

            let next_direc = trace.adjacent().into_iter().find(|&x| x != -direc).unwrap();

            let next_coord = coord + direc;

            // If this addition would result in faulty connections, ignore it
            if Direction::ALL.into_iter().any(|other_direc| {
                let adjacent_cell = get_cell(next_coord + other_direc, &slots);

                match adjacent_cell {
                    GridCell::Obstruction => other_direc == next_direc,
                    GridCell::DamagedTrace => false,
                    GridCell::Trace(other_trace) => {
                        if trace.adjacent().contains(&other_direc) {
                            !other_trace.adjacent().contains(&-other_direc)
                        } else {
                            other_trace.adjacent().contains(&-other_direc)
                        }
                    }
                }
            }) {
                continue;
            }

            // If this addition would result in a trapped cell, ignore it
            if Direction::ALL.into_iter().any(|other_direc| {
                if other_direc == -direc || other_direc == next_direc {
                    return false;
                }

                let cell_coord = next_coord + other_direc;

                if get_cell(cell_coord, &slots) != GridCell::DamagedTrace {
                    return false;
                }

                Direction::ALL.into_iter().all(|other_other_direc| {
                    if other_other_direc == -other_direc {
                        return true;
                    }

                    get_cell(cell_coord + other_other_direc, &slots) != GridCell::DamagedTrace
                })
            }) {
                continue;
            }

            let mut new_slots = slots.clone();

            new_slots.insert(next_coord, GridCell::Trace(trace));

            queue.push((new_slots, next_coord, next_direc, count - 1));
        }
    }

    panic!("Could not build single loop")
}

pub fn board_print_time(board: &Vec<Vec<GridCell>>) -> u64 {
    let mut total = 0;

    for i in 0..board.len() {
        for j in 0..board[i].len() {
            if let GridCell::Trace(trace) = board[i][j] {
                total += trace.print_time_ms() * (1 + i as u64 + j as u64 * 1000)
            }
        }
    }

    total
}

pub fn print_board(board: &Vec<Vec<GridCell>>) {
    for row in board {
        println!(
            "{}",
            String::from_iter(row.into_iter().map(|x| Into::<char>::into(*x)))
        );
    }
}
