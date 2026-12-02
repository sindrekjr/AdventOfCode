use crate::core::{Part, Solution};

pub fn solve(part: Part, input: String) -> Option<String> {
    match part {
        Part::P1 => Day02::solve_part_one(input),
        Part::P2 => Day02::solve_part_two(input),
    }
}

struct Day02;

#[allow(unused_variables)]
impl Solution for Day02 {
    fn solve_part_one(input: String) -> Option<String> {
        Some(count_steps(input).to_string())
    }

    fn solve_part_two(input: String) -> Option<String> {
        let mut program: Vec<_> = input.chars().collect();
        program.sort_by_key(|&ch| "rvbgyo".find(ch).unwrap());
        Some(count_steps(program.iter().collect()).to_string())
    }
}

const WAYPOINTS: &str = "roygbv";

fn count_steps(program: String) -> usize {
    program
        .chars()
        .fold((0, 0), |acc, ch| {
            let index = acc.0;
            let steps = acc.1;
            let point = WAYPOINTS.find(ch).unwrap();

            if point > index {
                (point, steps + (point - index))
            } else {
                (point, steps + point + (WAYPOINTS.len() - index))
            }
        })
        .1
}
