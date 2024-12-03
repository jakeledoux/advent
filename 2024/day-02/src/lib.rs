use itertools::Itertools;

pub fn same_direction(input: &[usize]) -> bool {
    input.is_sorted() || input.iter().rev().is_sorted()
}

pub fn distance_within(input: &[usize], min: usize, max: usize) -> bool {
    input.into_iter().tuple_windows().all(|(&a, &b)| {
        let dist = (a as isize - b as isize).abs() as usize;
        dist >= min && dist <= max
    })
}

pub fn part_one(input: &'static str) -> usize {
    let input = parse_input(input);
    input
        .into_iter()
        .filter(|report| same_direction(report) && distance_within(report, 1, 3))
        .count()
}

pub fn part_two(input: &'static str) -> usize {
    let input = parse_input(input);
    input
        .into_iter()
        .filter(|report| {
            if same_direction(report) && distance_within(report, 1, 3) {
                return true;
            }
            for i in 0..report.len() {
                let mut copy = report.clone();
                copy.remove(i);
                if same_direction(&copy) && distance_within(&copy, 1, 3) {
                    return true;
                }
            }
            return false;
        })
        .count()
}

fn parse_input(input: &'static str) -> Vec<Vec<usize>> {
    input
        .lines()
        .filter_map(|s| match s.trim() {
            "" => None,
            _ => Some(s.trim()),
        })
        .map(|s| {
            s.split_whitespace()
                .map(|s| s.parse().expect("always number"))
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{part_one, part_two};

    const SAMPLE: &str = include_str!("../sample.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(SAMPLE), 2);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(SAMPLE), 4);
    }
}
