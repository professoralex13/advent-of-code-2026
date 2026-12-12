use std::{error::Error, fs};

use advent_of_code::day6::{self, pin_grid};

fn read_text(file: &str) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(fs::read(file)?)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    simple_logger::init()?;

    let input = read_text("inputs/day6.txt")?;

    let map = day6::parse_grid_string(input.trim());

    let grid = day6::build_grid(&map);

    println!(
        "{:?}",
        pin_grid(grid, [(1, 47, 30), (2, 29, 59), (3, 56, 35)], 2026)
    );

    Ok(())
}
