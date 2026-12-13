use std::{error::Error, fs};

use advent_of_code::day9::{self, GridCell};

fn read_text(file: &str) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(fs::read(file)?)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    simple_logger::init()?;

    let input = read_text("inputs/day9.txt")?;

    // let input = "..........
    //         .|.F..|...
    //         ..|....-..
    //         ...L.F-..J
    //         L...#...-.
    //         .....-...|
    //         ..7#L..|..
    //         |.........
    //         ..||..-.-.
    //         ..........";

    let base = day9::parse_board(&input);

    //     let width = 5;
    //
    //     let base = (0..width * 2)
    //         .map(|_| (0..width).map(|_| GridCell::DamagedTrace).collect())
    //         .collect();

    let populated = day9::populate_board_definite(base);

    day9::print_board(&populated);

    println!("print time: {}us", day9::board_print_time(&populated));

    let single_loop_filled = day9::fill_single_loop(populated);

    day9::print_board(&single_loop_filled);

    println!(
        "print time full: {}us",
        day9::board_print_time(&single_loop_filled)
    );

    Ok(())
}
