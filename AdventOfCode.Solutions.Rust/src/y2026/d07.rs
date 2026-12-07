use std::collections::{HashMap, HashSet, VecDeque};

use crate::core::{Part, Solution};

pub fn solve(part: Part, input: String) -> Option<String> {
    match part {
        Part::P1 => Day07::solve_part_one(input),
        Part::P2 => Day07::solve_part_two(input),
    }
}

struct Day07;

#[allow(unused_variables)]
impl Solution for Day07 {
    fn solve_part_one(input: String) -> Option<String> {
        let mut locations: HashMap<&str, (i32, i32)> = HashMap::new();
        let mut queue = VecDeque::new();
        let mut seen = HashSet::new();

        let from = |diff: &str, (rel_x, rel_y)| -> (i32, i32) {
            let (diff_x, diff_y) = diff.split_once(',').unwrap();
            let (diff_x, diff_y): (i32, i32) = (diff_x.parse().unwrap(), diff_y.parse().unwrap());
            (rel_x + diff_x, rel_y + diff_y)
        };

        let between = |(a_x, a_y), (b_x, b_y)| -> (i32, i32) {
            let (diff_x, diff_y) = ((a_x - b_x) / 2, (a_y - b_y) / 2);
            (b_x + diff_x, b_y + diff_y)
        };

        for line in input.lines() {
            let (location, instr) = line.split_once(" is ").unwrap();
            seen.insert(location);

            if let Some(instr) = instr.strip_prefix("at ") {
                let (x, y) = instr.split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                locations.insert(location, (x, y));
            }

            if let Some((diff, relative)) = instr.split_once(" from ") {
                if !locations.contains_key(relative) {
                    queue.push_back(line);
                    continue;
                }

                let (rel_x, rel_y) = locations[relative];
                let (x, y) = from(diff, (rel_x, rel_y));
                locations.insert(location, (x, y));
            }

            if let Some(instr) = instr.strip_prefix("between ") {
                let (rel_a, rel_b) = instr.split_once(" and ").unwrap();

                if !locations.contains_key(rel_a) || !locations.contains_key(rel_b) {
                    queue.push_back(line);
                    continue;
                }

                let rel_a = locations[rel_a];
                let rel_b = locations[rel_b];
                let (x, y) = between(rel_a, rel_b);
                locations.insert(location, (x, y));
            }
        }

        while let Some(line) = queue.pop_front() {
            let (location, instr) = line.split_once(" is ").unwrap();

            if let Some((diff, relative)) = instr.split_once(" from ") {
                if !locations.contains_key(relative) {
                    if seen.contains(relative) {
                        queue.push_back(line);
                    } else {
                        seen.remove(location);
                    }
                    continue;
                }

                let (rel_x, rel_y) = locations[relative];
                let (x, y) = from(diff, (rel_x, rel_y));
                locations.insert(location, (x, y));
            }

            if let Some(instr) = instr.strip_prefix("between ") {
                let (rel_a, rel_b) = instr.split_once(" and ").unwrap();

                if !locations.contains_key(rel_a) || !locations.contains_key(rel_b) {
                    if seen.contains(rel_a) && seen.contains(rel_b) {
                        queue.push_back(line);
                    } else {
                        seen.remove(location);
                    }
                    continue;
                }

                let rel_a = locations[rel_a];
                let rel_b = locations[rel_b];
                let (x, y) = between(rel_a, rel_b);
                locations.insert(location, (x, y));
            }
        }

        locations
            .get("SHOVEL")
            .map(|coor| format!("{},{}", coor.0, coor.1))
    }

    fn solve_part_two(input: String) -> Option<String> {
        None
    }
}
