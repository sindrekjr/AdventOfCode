use crate::core::{Part, Solution};

pub fn solve(part: Part, input: String) -> Option<String> {
    match part {
        Part::P1 => Day04::solve_part_one(input),
        Part::P2 => Day04::solve_part_two(input),
    }
}

struct Day04;

const COLOURS: &str = "roygbv";

#[allow(unused_variables)]
impl Solution for Day04 {
    fn solve_part_one(input: String) -> Option<String> {
        let mut sum = 0;

        for line in input.lines() {
            let mut colour_count: usize = 0;
            for colour in COLOURS.chars() {
                if line.contains(colour) {
                    colour_count += 1;
                }
            }

            if colour_count < 2 {
                sum += 1;
                continue;
            }

            let bytes = line.as_bytes();
            'start: for i in colour_count..=bytes.len() {
                for j in 0..i {
                    let mut first_ch = None;

                    for k in (j..bytes.len()).step_by(i) {
                        let ch = bytes[k];
                        if ch == b'?' {
                            continue;
                        }

                        match first_ch {
                            None => first_ch = Some(ch),
                            Some(target) if target != ch => continue 'start,
                            _ => {}
                        }
                    }
                }

                sum += i;
                break;
            }
        }

        Some(sum.to_string())
    }

    fn solve_part_two(input: String) -> Option<String> {
        None
    }
}
