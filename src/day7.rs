use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use logging_timer::time;
use nalgebra::{DMatrix, DVector};
use nalgebra_sparse::CooMatrix;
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
pub fn solve_system<'a>(target: &str, eqs: Vec<Equation>) -> (u32, u32) {
    let valid_keys: HashSet<_> = eqs.iter().flat_map(|eq| eq.keys()).collect();

    let indices: HashMap<_, _> = valid_keys
        .into_iter()
        .enumerate()
        .map(|(i, key)| (key, i))
        .collect();

    let mut matrix = CooMatrix::new(eqs.len() * 2, indices.len() * 2);

    let mut b = DVector::from(vec![0.0; eqs.len() * 2]);

    for (row_index, Equation(key, eq)) in eqs.iter().enumerate() {
        match eq {
            &Position::At(x, y) => {
                matrix.push(row_index * 2, indices[key] * 2, 1.0);
                matrix.push(row_index * 2 + 1, indices[key] * 2 + 1, 1.0);

                b[row_index * 2] = x as f64;
                b[row_index * 2 + 1] = y as f64;
            }
            &Position::Offset(dx, dy, from) => {
                matrix.push(row_index * 2, indices[key] * 2, 1.0);
                matrix.push(row_index * 2 + 1, indices[key] * 2 + 1, 1.0);

                matrix.push(row_index * 2, indices[from] * 2, -1.0);
                matrix.push(row_index * 2 + 1, indices[from] * 2 + 1, -1.0);

                b[row_index * 2] = dx as f64;
                b[row_index * 2 + 1] = dy as f64;
            }
            &Position::Between(a, b) => {
                matrix.push(row_index * 2, indices[key] * 2, 2.0);
                matrix.push(row_index * 2 + 1, indices[key] * 2 + 1, 2.0);

                matrix.push(row_index * 2, indices[a] * 2, -1.0);
                matrix.push(row_index * 2 + 1, indices[a] * 2 + 1, -1.0);

                matrix.push(row_index * 2, indices[b] * 2, -1.0);
                matrix.push(row_index * 2 + 1, indices[b] * 2 + 1, -1.0);
            }
        }
    }

    let svd = DMatrix::from(&matrix).svd(true, true);

    let result = svd.solve(&b, 1e-9).unwrap();

    (
        result[indices[target] * 2].round() as u32,
        result[indices[target] * 2 + 1].round() as u32,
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
