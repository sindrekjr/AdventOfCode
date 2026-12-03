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
        let map: Vec<HashSet<usize>> = input
            .lines()
            .map(|line| {
                line.chars()
                    .enumerate()
                    .filter_map(move |(x, ch)| if ch == '#' { Some(x) } else { None })
                    .collect()
            })
            .collect();
        let length = map.len();

        let mut squares: u32 = 0;
        for y in 0..length - 1 {
            for x in 0..length - 1 {
                if !map[y].contains(&x) {
                    continue;
                }

                for p in 1..length - x {
                    if y + p >= map.len() { continue; }
                    let x2 = x + p;
                    let y2 = y + p;
                    if map[y].contains(&x2) && map[y2].contains(&x) && map[y2].contains(&x2) {
                        // println!("Found square at {:?} {:?} {:?} {:?}", (x, y), (x2, y), (x, y2), (x2, y2));
                        squares += 1;
                    }
                }
            }
        }

        Some(squares.to_string())
    }

    fn solve_part_two(input: String) -> Option<String> {
        None
    }
}
