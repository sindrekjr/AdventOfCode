use std::collections::HashMap;

use crate::core::{Part, Solution};

pub fn solve(part: Part, input: String) -> Option<String> {
    match part {
        Part::P1 => Day01::solve_part_one(input),
        Part::P2 => Day01::solve_part_two(input),
    }
}

struct Day01;

#[allow(unused_variables)]
impl Solution for Day01 {
    fn solve_part_one(input: String) -> Option<String> {
        let mut occurrences = map_occurrences(&input);
        occurrences.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
        Some(
            occurrences
                .iter()
                .take(3)
                .filter_map(|&(id, _)| id.parse::<u32>().ok())
                .product::<u32>()
                .to_string(),
        )
    }

    fn solve_part_two(input: String) -> Option<String> {
        let mut occurrences = map_occurrences(&input);
        occurrences.sort_by_key(|&(_, count)| count);
        Some(
            occurrences
                .iter()
                .take(3)
                .filter_map(|&(id, _)| id.parse::<u32>().ok())
                .product::<u32>()
                .to_string(),
        )
    }
}

fn map_occurrences(input: &str) -> Vec<(&str, u32)> {
    input
        .lines()
        .fold(HashMap::new(), |mut acc, id| {
            *acc.entry(id).or_insert(0) += 1;
            acc
        })
        .into_iter()
        .collect()
}
