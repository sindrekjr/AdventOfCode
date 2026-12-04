use std::collections::HashSet;

use crate::core::{Part, Solution};

pub fn solve(part: Part, input: String) -> Option<String> {
    match part {
        Part::P1 => Day03::solve_part_one(input),
        Part::P2 => Day03::solve_part_two(input),
    }
}

struct Day03;

#[allow(unused_variables)]
impl Solution for Day03 {
    fn solve_part_one(input: String) -> Option<String> {
        let length = input.lines().next().unwrap().len();
        let trees = map_points(&input);

        let mut squares: u32 = 0;
        for &(x, y) in &trees {
            for p in 1..length - x {
                if y + p >= length {
                    continue;
                }

                let x2 = x + p;
                let y2 = y + p;
                if trees.contains(&(x, y2)) && trees.contains(&(x2, y)) && trees.contains(&(x2, y2))
                {
                    squares += 1;
                }
            }
        }

        Some(squares.to_string())
    }

    fn solve_part_two(input: String) -> Option<String> {
        let length = input.lines().next().unwrap().len();
        let trees = map_points(&input);

        let mut squares = 0;
        for &(x, y) in &trees {
            for a in 1..length - x {
                for b in 0..=x.min(a.max(length)) {
                    if trees.contains(&(x + a, y + b))
                        && trees.contains(&(x + a - b, y + a + b))
                        && trees.contains(&(x - b, y + a))
                    {
                        squares += 1;
                    }
                }
            }
        }

        Some(squares.to_string())
    }
}

fn map_points(input: &str) -> HashSet<(usize, usize)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(
                move |(x, ch)| {
                    if ch == '#' {
                        Some((x, y))
                    } else {
                        None
                    }
                },
            )
        })
        .collect()
}
