use crate::core::{Part, Solution};

pub fn solve(part: Part, input: String) -> Option<String> {
    match part {
        Part::P1 => Day08::solve_part_one(input),
        Part::P2 => Day08::solve_part_two(input),
    }
}

struct Day08;

#[allow(unused_variables)]
impl Solution for Day08 {
    fn solve_part_one(input: String) -> Option<String> {
        let (mut seed, start, length) = parse_input(input);
        let required_length = start + length;

        let mut n = 0;
        while seed.len() < required_length {
            let slice: Vec<char> = seed[n..n + n + 1].chars().rev().collect();
            for ch in slice {
                seed.push(ch);
            }
            n += 1;
        }
        Some(seed[start - 1..start - 1 + length].to_string())
    }

    fn solve_part_two(input: String) -> Option<String> {
        None
    }
}

fn parse_input(input: String) -> (String, usize, usize) {
    let mut lines = input.lines();

    (
        lines
            .next()
            .unwrap()
            .strip_prefix("Seed: ")
            .unwrap()
            .to_string(),
        lines
            .next()
            .unwrap()
            .strip_prefix("Password start: ")
            .unwrap()
            .parse()
            .unwrap(),
        lines
            .next()
            .unwrap()
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap(),
    )
}
