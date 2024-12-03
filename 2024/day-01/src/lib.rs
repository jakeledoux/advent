use itertools::Itertools;

pub fn part_one(input: &'static str) -> i64 {
    let (a, b) = parse_input(input);
    a.into_iter()
        .zip(b.into_iter())
        .map(|(a, b)| (a - b).abs())
        .sum()
}

pub fn part_two(input: &'static str) -> i64 {
    let (a, b) = parse_input(input);
    a.into_iter()
        .map(|n| n * b.iter().filter(|n2| **n2 == n).count() as i64)
        .sum()
}

fn parse_input(input: &'static str) -> (Vec<i64>, Vec<i64>) {
    let (mut a, mut b): (Vec<i64>, Vec<i64>) = input
        .lines()
        .filter_map(|s| match s.trim() {
            "" => None,
            _ => Some(s.trim()),
        })
        .map(|line| {
            line.split_whitespace()
                .map(|s| s.parse::<i64>().expect("this has to be a number"))
                .collect_tuple()
                .expect("there are only ever two items")
        })
        .unzip();

    a.sort();
    b.sort();

    (a, b)
}

#[cfg(test)]
mod tests {
    use super::{part_one, part_two};

    const SAMPLE: &str = include_str!("../sample.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(SAMPLE), 11);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(SAMPLE), 31);
    }
}
