use std::{error::Error, fs};

use advent_of_code::day8;

fn read_text(file: &str) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(fs::read(file)?)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    simple_logger::init()?;

    // let input = read_text("inputs/day7.txt")?;

    println!(
        "{:?}",
        day8::find_password_fast("hgvrmpqj", 100000000000000 + 1557, 16)
    );

    Ok(())
}
