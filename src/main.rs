use std::{error::Error, fs};

use advent_of_code::day5;

fn read_text(file: &str) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(fs::read(file)?)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    simple_logger::init()?;

    let input = day5::parse_button_string(&read_text("inputs/day5.txt")?);

    println!("{}", day5::microwave_sum_capped(input));

    Ok(())
}
