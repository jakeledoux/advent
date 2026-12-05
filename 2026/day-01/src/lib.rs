use itertools::Itertools;

use std::collections::HashMap;

pub fn part_one(input: &'static str) -> usize {
    let input = parse_input(input);

    let mut counter: HashMap<usize, usize> = HashMap::new();
    input.iter().for_each(|n| {
        if !counter.contains_key(n) {
            counter.insert(*n, 0);
        }
        *counter.get_mut(n).expect("value now exists") += 1;
    });

    counter
        .into_iter()
        .sorted_by_key(|(_k, v)| *v)
        .rev()
        .map(|(k, _v)| k)
        .take(3)
        .product()
}

pub fn part_two(input: &'static str) -> usize {
    let input = parse_input(input);

    let mut counter: HashMap<usize, usize> = HashMap::new();
    input.iter().for_each(|n| {
        if !counter.contains_key(n) {
            counter.insert(*n, 0);
        }
        *counter.get_mut(n).expect("value now exists") += 1;
    });

    counter
        .into_iter()
        .sorted_by_key(|(_k, v)| *v)
        .map(|(k, _v)| k)
        .take(3)
        .product()
}

fn parse_input(input: &'static str) -> Vec<usize> {
    input
        .lines()
        .filter_map(|s| match s.trim() {
            "" => None,
            _ => Some(s.trim()),
        })
        .map(|s| s.parse().expect("valid int"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{part_one, part_two};

    const SAMPLE: &str = include_str!("../sample.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(SAMPLE), 186276);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(SAMPLE), 193050);
    }
}
