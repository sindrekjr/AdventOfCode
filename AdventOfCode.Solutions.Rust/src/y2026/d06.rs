use std::collections::HashMap;

use crate::core::{Part, Solution};

pub fn solve(part: Part, input: String) -> Option<String> {
    match part {
        Part::P1 => Day06::solve_part_one(input),
        Part::P2 => Day06::solve_part_two(input),
    }
}

struct Day06;

#[allow(unused_variables)]
impl Solution for Day06 {
    fn solve_part_one(input: String) -> Option<String> {
        let mut lights: HashMap<u32, Vec<u32>> = HashMap::new();
        for line in input.lines() {
            let (light, wires) = line.split_once('-').unwrap();
            let light = light.parse().unwrap();
            let mut wires: Vec<_> = wires.split(',').map(|s| s.parse().unwrap()).collect();

            for wire in &wires {
                let wires = lights.entry(*wire).or_insert(vec![]);
                wires.push(light);
            }

            let entry = lights.entry(light).or_insert(vec![]);
            entry.append(&mut wires);
        }

        let mut distances: HashMap<u32, u32> = HashMap::new();
        let mut queue: Vec<_> = lights
            .iter()
            .filter_map(|(light, wires)| {
                if wires.len() < 4 {
                    distances.insert(*light, 0);
                    Some(*light)
                } else {
                    None
                }
            })
            .collect();

        let mut best = (0, 0);
        let mut i = 0;
        while i < queue.len() {
            let light = queue[i];
            i += 1;

            let distance = distances[&light];
            for wire in &lights[&light] {
                if !distances.contains_key(&wire) {
                    let distance = distance + 1;
                    distances.insert(*wire, distance);
                    queue.push(*wire);

                    if best.1 < distance {
                        best = (*wire, distance);
                    }
                }
            }
        }

        Some(best.0.to_string())
    }

    fn solve_part_two(input: String) -> Option<String> {
        None
    }
}
