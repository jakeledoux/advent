use std::collections::HashSet;

use ndarray::Array2;

const TARGET: &str = "XMAS";

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
struct El {
    x: usize,
    y: usize,
    c: char,
}

impl PartialEq<char> for El {
    fn eq(&self, other: &char) -> bool {
        &self.c == other
    }
}

pub fn part_one(input: &'static str) -> usize {
    let input = parse_input(input);

    let mut found: HashSet<El> = HashSet::new();

    let mut count = 0;

    for row in input.rows() {
        for window in row.windows(4) {
            if window.iter().map(|el| el.c).collect::<String>() == TARGET {
                window.for_each(|el| {
                    count += 1;
                    found.insert(*el);
                });
            }
        }
    }

    for row in input.columns() {
        for window in row.windows(4) {
            if window.iter().map(|el| el.c).collect::<String>() == TARGET {
                window.for_each(|el| {
                    count += 1;
                    found.insert(*el);
                });
            }
        }
    }

    count
}

pub fn part_two(input: &'static str) -> usize {
    let input = parse_input(input);
    0
}

fn parse_input(input: &'static str) -> Array2<El> {
    let matrix = input
        .lines()
        .filter_map(|s| match s.trim() {
            "" => None,
            _ => Some(s.trim()),
        })
        .enumerate()
        .map(|(y, s)| s.chars().enumerate().map(|(x, c)| El { x, y, c }).collect())
        .collect::<Vec<Vec<El>>>();
    let shape = (matrix[0].len(), matrix.len());
    Array2::from_shape_vec(
        shape,
        matrix.into_iter().flat_map(|v| v.into_iter()).collect(),
    )
    .unwrap()
}

#[cfg(test)]
mod tests {
    use super::{part_one, part_two};

    const SAMPLE: &str = include_str!("../sample.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(SAMPLE), 18);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(SAMPLE), 0);
    }
}
