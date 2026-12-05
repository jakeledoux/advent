use std::str::FromStr;

use strum::EnumString;

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString)]
enum Color {
    #[strum(serialize = "r")]
    Red,
    #[strum(serialize = "o")]
    Orange,
    #[strum(serialize = "y")]
    Yellow,
    #[strum(serialize = "g")]
    Green,
    #[strum(serialize = "b")]
    Blue,
    #[strum(serialize = "v")]
    Violet,
}

fn rainbow_road(i: usize) -> Color {
    [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ][i % 6]
}

fn distance(index: usize, color: Color) -> usize {
    let index = (index + 1) % 6;
    let color_n = match color {
        Color::Red => 0,
        Color::Orange => 1,
        Color::Yellow => 2,
        Color::Green => 3,
        Color::Blue => 4,
        Color::Violet => 5,
    };

    (color_n + 6 - index) % 6 + 1
}

pub fn part_one(input: &'static str) -> usize {
    let program = parse_input(input);

    let mut index = 0;

    for color in program.into_iter() {
        loop {
            index += 1;
            if rainbow_road(index) == color {
                break;
            }
        }
    }

    index
}

pub fn part_two(input: &'static str) -> usize {
    let mut program = parse_input(input);

    let mut index = 0;

    while !program.is_empty() {
        program.sort_by_key(|&c| distance(index, c));
        let next_step = program.pop().expect("progam is not empty");
        index += distance(index, next_step);
    }

    index
}

fn parse_input(input: &'static str) -> Vec<Color> {
    input
        .chars()
        .filter_map(|c| Color::from_str(&c.to_string()).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{part_one, part_two};

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), 16);
        assert_eq!(part_one("roygbv"), 11);
        assert_eq!(part_one("vbgyor"), 30);
        assert_eq!(part_one("vvvvvv"), 35);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), 32);
        assert_eq!(part_two("vrvbvg"), 33);
        assert_eq!(part_two("groovyyoyo"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv"), 103);
    }
}
