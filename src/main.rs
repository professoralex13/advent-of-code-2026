use std::{collections::HashSet, error::Error, fs};

use advent_of_code::day7::{self, solve_system};

fn read_text(file: &str) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(fs::read(file)?)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    simple_logger::init()?;

    let input = read_text("inputs/day7.txt")?;

    let instructions = day7::parse_instructions(input.trim());

    println!("{:?}", solve_system("X", instructions));

    Ok(())
}
