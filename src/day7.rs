use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use logging_timer::time;
use nalgebra::MatrixXx2;
use nalgebra_sparse::{CooMatrix, CscMatrix, factorization::CscCholesky};
use regex::Regex;

#[derive(Debug)]
pub enum Position<'a> {
    At(u32, u32),
    Offset(i32, i32, &'a str),
    Between(&'a str, &'a str),
}

#[derive(Debug)]
pub struct Equation<'a>(&'a str, Position<'a>);

impl<'a> Equation<'a> {
    fn keys(&self) -> Vec<&str> {
        let Self(key, pos) = self;

        match pos {
            &Position::At(_, _) => vec![*key],
            &Position::Offset(_, _, x) => vec![*key, x],
            &Position::Between(a, b) => vec![*key, a, b],
        }
    }
}

#[time]
pub fn solve_system<'a>(target: &str, eqs: &Vec<Equation>) -> (u32, u32) {
    let keys: HashSet<_> = eqs.iter().flat_map(|eq| eq.keys()).collect();

    let indices: HashMap<_, _> = keys
        .into_iter()
        .enumerate()
        .map(|(i, key)| (key, i))
        .collect();

    let mut matrix = CooMatrix::new(eqs.len(), indices.len());
    let mut b = MatrixXx2::zeros(eqs.len());

    for (row_index, Equation(key, eq)) in eqs.iter().enumerate() {
        match eq {
            &Position::At(x, y) => {
                matrix.push(row_index, indices[key], 1.0);

                b[(row_index, 0)] = x as f64;
                b[(row_index, 1)] = y as f64;
            }
            &Position::Offset(dx, dy, from) => {
                matrix.push(row_index, indices[key], 1.0);
                matrix.push(row_index, indices[from], -1.0);

                b[(row_index, 0)] = dx as f64;
                b[(row_index, 1)] = dy as f64;
            }
            &Position::Between(a, b) => {
                matrix.push(row_index, indices[key], 2.0);
                matrix.push(row_index, indices[a], -1.0);
                matrix.push(row_index, indices[b], -1.0);
            }
        }
    }

    let a = CscMatrix::from(&matrix);

    let y = CscCholesky::factor(&(&a * &a.transpose()))
        .unwrap()
        .solve(&b);

    let result = &a.transpose() * &y;

    (
        result[(indices[target], 0)].round() as u32,
        result[(indices[target], 1)].round() as u32,
    )
}

#[time]
pub fn parse_instructions<'a>(input: &'a str) -> Vec<Equation<'a>> {
    input
        .split("\n")
        .map(|row| {
            if let Some([_, Some(key), Some(x), Some(y)]) =
                Regex::new(r"^([A-Z]*) is at ([0-9]+),([0-9]+)$")
                    .unwrap()
                    .captures(row)
                    .and_then(|x| x.iter().collect_array())
            {
                Equation(
                    key.as_str(),
                    Position::At(x.as_str().parse().unwrap(), y.as_str().parse().unwrap()),
                )
            } else if let Some([_, Some(key), Some(dx), _, Some(dy), _, Some(from)]) =
                Regex::new(r"^([A-Z]*) is ((\+|-)[0-9]+),((\+|-)[0-9]+) from ([A-Z]*)$")
                    .unwrap()
                    .captures(row)
                    .and_then(|x| x.iter().collect_array())
            {
                let key = key.as_str();
                let dx = dx.as_str().parse().unwrap();
                let dy = dy.as_str().parse().unwrap();
                let from = from.as_str();

                Equation(key, Position::Offset(dx, dy, from))
            } else if let Some([_, Some(key), Some(a), Some(b)]) =
                Regex::new(r"^([A-Z]*) is between ([A-Z]*) and ([A-Z]*)$")
                    .unwrap()
                    .captures(row)
                    .and_then(|x| x.iter().collect_array())
            {
                Equation(key.as_str(), Position::Between(a.as_str(), b.as_str()))
            } else {
                panic!("Unknown instruction {row}");
            }
        })
        .collect()
}
