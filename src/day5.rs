use itertools::{Itertools, repeat_n};
use regex::Regex;
use std::collections::HashSet;

fn to_octal(mut input: u32) -> u32 {
    let mut output = 0;

    while input > 0 {
        let exp = input.ilog(8);

        input -= 8u32.pow(exp);
        output += 10u32.pow(exp);
    }

    output
}

fn replace_digits(mut input: u32, from: u32, to: u32) -> u32 {
    let num_digits = input.checked_ilog10().unwrap_or(0) + 1;

    for n in 0..num_digits {
        if input % 10u32.pow(n + 1) / 10u32.pow(n) == from {
            input -= 10u32.pow(n) * from;
            input += 10u32.pow(n) * to;
        }
    }

    input
}

#[derive(Debug, Clone)]
pub enum Operation {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Operation {
    fn apply(&self, input: u32) -> u32 {
        match self {
            Operation::Append(x) => input * 10 + x,
            Operation::Multiply(x) => input * x,
            Operation::Divide(x) => input / x,
            &Operation::Replace(a, b) => replace_digits(input, a, b),
            Operation::Octal => to_octal(input),
            Operation::Backspace => input / 10,
        }
    }
}

pub fn microwave_sum(instructions: Vec<Operation>) -> u32 {
    let mut nums = HashSet::new();

    for n in 1..=3 {
        for instructions in repeat_n(instructions.iter(), n).multi_cartesian_product() {
            nums.insert(instructions.into_iter().fold(0, |curr, op| op.apply(curr)));
        }
    }

    nums.into_iter().sum()
}

pub fn microwave_sum_capped(instructions: Vec<Operation>) -> u32 {
    let mut visited = HashSet::<u32>::new();

    let mut queue = vec![0];

    while let Some(thing) = queue.pop() {
        if visited.contains(&thing) {
            continue;
        }

        visited.insert(thing);

        for op in &instructions {
            let new = op.apply(thing);

            if new.checked_ilog10().unwrap_or(0) < 4 {
                queue.push(new);
            }
        }
    }

    visited.into_iter().sum()
}

pub fn parse_button_string(input: &str) -> Vec<Operation> {
    input
        .trim()
        .split(" ")
        .map(|string| {
            if string == "[bksp]" {
                Operation::Backspace
            } else if string == "[oct]" {
                Operation::Octal
            } else if let Some([_, Some(a), Some(b)]) = Regex::new(r"^\[(\d)->(\d)\]$")
                .unwrap()
                .captures(string)
                .and_then(|x| x.iter().collect_array())
            {
                Operation::Replace(a.as_str().parse().unwrap(), b.as_str().parse().unwrap())
            } else if let Some([_, Some(x)]) = Regex::new(r"^\[/(\d)\]$")
                .unwrap()
                .captures(string)
                .and_then(|x| x.iter().collect_array())
            {
                Operation::Divide(x.as_str().parse().unwrap())
            } else if let Some([_, Some(x)]) = Regex::new(r"^\[\*(\d)\]$")
                .unwrap()
                .captures(string)
                .and_then(|x| x.iter().collect_array())
            {
                Operation::Multiply(x.as_str().parse().unwrap())
            } else if let Some([_, Some(x)]) = Regex::new(r"^\[(\d)\]$")
                .unwrap()
                .captures(string)
                .and_then(|x| x.iter().collect_array())
            {
                Operation::Append(x.as_str().parse().unwrap())
            } else {
                panic!("Unknown button {string}");
            }
        })
        .collect()
}

#[cfg(test)]
mod test {
    use crate::day5::{microwave_sum, microwave_sum_capped, parse_button_string, to_octal};

    #[test]
    fn octal() {
        assert_eq!(to_octal(123), 173);
        assert_eq!(to_octal(173), 255);
        assert_eq!(to_octal(8), 10);
        assert_eq!(to_octal(0), 0);
    }

    #[test]
    fn instruction_sum() {
        let input = parse_button_string("[9] [*9] [/2] [1->9] [oct] [bksp]");

        assert_eq!(microwave_sum(input), 4268);
    }

    #[test]
    fn instruction_sum_capped() {
        let input = parse_button_string("[9] [*9] [/2] [1->9] [oct] [bksp]");

        assert_eq!(microwave_sum_capped(input), 35332647);
    }
}
