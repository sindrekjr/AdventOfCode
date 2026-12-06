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
        let lights = parse_nodes(input);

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
        let lights = parse_nodes(input);
        let corners = find_corner_nodes(&lights);
        let border_length = lights.len().isqrt() as u32;

        let corner_a = corners[0];
        let distances_from_a = calculate_distances(&lights, corner_a);

        let corner_b = *corners
            .iter()
            .find(|candidate| distances_from_a[candidate] == border_length - 1)
            .unwrap();
        let distances_from_b = calculate_distances(&lights, corner_b);

        let mut grid_map = HashMap::new();
        for (light, _) in lights {
            let distance_a = distances_from_a[&light];
            let distance_b = distances_from_b[&light];
            let x = (distance_a + border_length - 1 - distance_b) / 2;
            let y = (distance_a + distance_b - (border_length - 1)) / 2;
            grid_map.insert(light, (x as i32, y as i32));
        }

        // const PINS: [(u32, (i32, i32)); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        const PINS: [(u32, (i32, i32)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

        ([
            |(x, y)| (x, y),
            |(x, y)| (-x, y),
            |(x, y)| (x, -y),
            |(x, y)| (-x, -y),
            |(x, y)| (y, x),
            |(x, y)| (-y, x),
            |(x, y)| (y, -x),
            |(x, y)| (-y, -x),
        ] as [fn((i32, i32)) -> (i32, i32); 8])
            .iter()
            .find_map(|transform| {
                let (id, (spec_x, spec_y)) = PINS[0];
                let (x, y) = transform(grid_map[&id]);
                let (diff_x, diff_y) = (spec_x - x, spec_y - y);

                if PINS.iter().all(|&(id, (spec_x, spec_y))| {
                    let (x, y) = transform(grid_map[&id]);
                    (x + diff_x, y + diff_y) == (spec_x, spec_y)
                }) {
                    // let (x, y) = transform(grid_map[&7]);
                    let (x, y) = transform(grid_map[&2026]);
                    Some(format!("{},{}", x + diff_x, y + diff_y))
                } else {
                    None
                }
            })
    }
}

fn parse_nodes(input: String) -> HashMap<u32, Vec<u32>> {
    let mut nodes: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines() {
        let (node, edges) = line.split_once('-').unwrap();
        let light = node.parse().unwrap();
        let mut edges: Vec<_> = edges.split(',').map(|s| s.parse().unwrap()).collect();

        for edge in &edges {
            let wires = nodes.entry(*edge).or_insert(vec![]);
            wires.push(light);
        }

        let entry = nodes.entry(light).or_insert(vec![]);
        entry.append(&mut edges);
    }

    nodes
}

fn find_corner_nodes(nodes: &HashMap<u32, Vec<u32>>) -> Vec<u32> {
    nodes
        .iter()
        .filter_map(|(node, edges)| if edges.len() == 2 { Some(*node) } else { None })
        .collect()
}

fn calculate_distances(nodes: &HashMap<u32, Vec<u32>>, target: u32) -> HashMap<u32, u32> {
    let mut distances = HashMap::from([(target, 0)]);
    let mut queue = vec![target];

    let mut i = 0;
    while i < queue.len() {
        let node = queue[i];
        i += 1;

        let distance = distances[&node];
        for edge in &nodes[&node] {
            if !distances.contains_key(&edge) {
                let distance = distance + 1;
                distances.insert(*edge, distance);
                queue.push(*edge);
            }
        }
    }

    distances
}
