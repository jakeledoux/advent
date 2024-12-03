use regex::Regex;

#[derive(Debug)]
enum Instruction {
    Do,
    Dont,
    Mul(usize, usize),
}

pub fn part_one(input: &'static str) -> usize {
    let input = parse_input(input);
    input.into_iter().map(|(a, b)| a * b).sum()
}

pub fn part_two(input: &'static str) -> usize {
    let input = parse_input_2(input);
    let mut enabled = true;
    let mut sum = 0;
    for instruction in input {
        match instruction {
            Instruction::Do => enabled = true,
            Instruction::Dont => enabled = false,
            Instruction::Mul(a, b) => {
                if enabled {
                    sum += a * b
                }
            }
        }
    }
    sum
}

fn parse_input(input: &'static str) -> Vec<(usize, usize)> {
    let p = Regex::new(r"mul\((\d+),(\d+)\)").unwrap();
    p.captures_iter(input)
        .map(|c| {
            (
                c.get(1).unwrap().as_str().parse().unwrap(),
                c.get(2).unwrap().as_str().parse().unwrap(),
            )
        })
        .collect()
}

fn parse_input_2(input: &'static str) -> Vec<Instruction> {
    let p = Regex::new(r"(mul|do|don't)\((?:(\d+),(\d+))?\)").unwrap();
    p.captures_iter(input)
        .map(|c| {
            let instruction = c.get(1).unwrap().as_str();
            match instruction {
                "do" => Instruction::Do,
                "don't" => Instruction::Dont,
                "mul" => Instruction::Mul(
                    c.get(2).unwrap().as_str().parse().unwrap(),
                    c.get(3).unwrap().as_str().parse().unwrap(),
                ),
                _ => unreachable!("never happens"),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{part_one, part_two};

    const SAMPLE: &str = include_str!("../sample.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(SAMPLE), 161);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two("xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))"),
            48
        );
    }
}
