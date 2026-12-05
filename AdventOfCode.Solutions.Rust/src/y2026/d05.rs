use std::collections::HashSet;

use crate::core::{Part, Solution};

pub fn solve(part: Part, input: String) -> Option<String> {
    match part {
        Part::P1 => Day05::solve_part_one(input),
        Part::P2 => Day05::solve_part_two(input),
    }
}

struct Day05;

#[allow(unused_variables)]
impl Solution for Day05 {
    fn solve_part_one(input: String) -> Option<String> {
        let buttons: Vec<_> = input.split_whitespace().map(parse_button).collect();

        let mut results: HashSet<u64> = HashSet::new();
        for a in &buttons {
            match a {
                Button::Append(_) => {}
                Button::Replace(0, _) => {}
                _ => continue,
            }

            let display: u64 = press_button(0, a);
            results.insert(display);
            // println!("Inserted {:?} from {:?}", display, a);

            for b in &buttons {
                let display = press_button(display, b);
                results.insert(display);
                // println!("Inserted {:?} from {:?} {:?}", display, a, b);

                for c in &buttons {
                    let display = press_button(display, c);
                    results.insert(display);
                    // println!("Inserted {:?} from {:?} {:?} {:?}", display, a, b, c);
                }
            }
        }

        Some(results.into_iter().sum::<u64>().to_string())
    }

    fn solve_part_two(input: String) -> Option<String> {
        let buttons: Vec<_> = input.split_whitespace().map(parse_button).collect();

        let mut results: HashSet<u64> = HashSet::new();
        let mut queue: Vec<u64> = vec![0];

        while let Some(display) = queue.pop() {
            if !results.insert(display) {
                continue;
            }

            queue.extend(
                buttons
                    .iter()
                    .map(|button| match press_button(display, button) {
                        pressed if pressed <= 9999 => pressed,
                        _ => display,
                    }),
            );
        }

        Some(results.into_iter().sum::<u64>().to_string())
    }
}

#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

fn parse_button(str: &str) -> Button {
    let stripped = str.strip_prefix('[').unwrap().strip_suffix(']').unwrap();

    if let Ok(n) = stripped.parse() {
        Button::Append(n)
    } else if let Some(n) = stripped.strip_prefix('*') {
        Button::Multiply(n.parse().unwrap())
    } else if let Some(n) = stripped.strip_prefix('/') {
        Button::Divide(n.parse().unwrap())
    } else if let Some((a, b)) = stripped.split_once("->") {
        Button::Replace(a.parse().unwrap(), b.parse().unwrap())
    } else {
        match stripped {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ => panic!(),
        }
    }
}

fn press_button(display: u64, button: &Button) -> u64 {
    match button {
        Button::Append(n) => (display * 10) + n,
        Button::Multiply(n) => display * n,
        Button::Divide(n) => display / n,
        Button::Replace(a, b) => display
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
        Button::Octal => format!("{display:o}").parse().unwrap(),
        Button::Backspace => display / 10,
    }
}
