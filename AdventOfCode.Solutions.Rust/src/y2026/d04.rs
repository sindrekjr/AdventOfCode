use crate::core::{Part, Solution};

pub fn solve(part: Part, input: String) -> Option<String> {
    match part {
        Part::P1 => Day04::solve_part_one(input),
        Part::P2 => Day04::solve_part_two(input),
    }
}

struct Day04;

#[allow(unused_variables)]
impl Solution for Day04 {
    fn solve_part_one(input: String) -> Option<String> {
        Some(
            input
                .lines()
                .map(calculate_barcode_cost)
                .sum::<usize>()
                .to_string(),
        )
    }

    fn solve_part_two(input: String) -> Option<String> {
        Some(calculate_barcode_cost(&input.replace("\n", "")).to_string())
    }
}

const COLOURS: &str = "roygbv";

fn calculate_barcode_cost(barcode: &str) -> usize {
    let mut colour_count: usize = 0;
    for colour in COLOURS.chars() {
        if barcode.contains(colour) {
            colour_count += 1;
        }
    }

    if colour_count < 2 {
        return 1;
    }

    let bytes = barcode.as_bytes();
    (colour_count..=bytes.len())
        .find(|&i| {
            (0..i).all(|j| {
                let mut first_ch = None;

                for k in (j..bytes.len()).step_by(i) {
                    let ch = bytes[k];
                    if ch == b'?' {
                        continue;
                    }

                    match first_ch {
                        None => first_ch = Some(ch),
                        Some(target) if target != ch => return false,
                        _ => {}
                    }
                }

                true
            })
        })
        .unwrap()
}
