/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 05
* Rust Solution
*
* Day 5: Rhythmic Factory
*
* https://adventofcode.com/2026/day/5
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::collections::HashSet;
use std::fmt::Display;

enum Button {
    Append(u64),
    Div(u64),
    Mul(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

fn press1(d: u64, b: &Button) -> u64 {
    match b {
        Button::Mul(n) => d * n,
        Button::Div(n) => d / n,
        Button::Oct => format!("{d:o}").parse().unwrap(),
        Button::Bksp => d / 10,
        Button::Append(a) => (d * 10) + a,
        Button::Replace(a, b) => d.to_string().replace(a, b).parse().unwrap(),
    }
}

fn press2(d: u64, b: &Button) -> u64 {
    let v = press1(d, b);
    if v > 9999 {
        d
    } else {
        v
    }
}

fn parse_button(button: &str) -> Button {
    match button.as_bytes() {
        b"oct" => Button::Oct,
        b"bksp" => Button::Bksp,
        [b'*', ..] => Button::Mul(button[1..].parse().unwrap()),
        [b'/', ..] => Button::Div(button[1..].parse().unwrap()),
        _ => match button.split_once("->") {
            Some((a, b)) => Button::Replace(a.to_string(), b.to_string()),
            None => Button::Append(button.parse().unwrap()),
        },
    }
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let buttons: Vec<Button> = input_data
        .split_whitespace()
        .map(|tok| parse_button(tok.trim_matches(['[', ']'])))
        .collect();

    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut current = vec![0];
    for _ in 0..3 {
        let mut next = Vec::new();
        for &d in &current {
            for b in &buttons {
                next.push(press1(d, b));
            }
        }
        seen.extend(&next);
        current = next;
    }
    Ok(seen.iter().sum::<u64>())
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let buttons: Vec<Button> = input_data
        .split_whitespace()
        .map(|tok| parse_button(tok.trim_matches(['[', ']'])))
        .collect();

    let mut seen: HashSet<u64> = HashSet::from([0]);
    let mut current = vec![0];
    while !current.is_empty() {
        let mut next = Vec::new();
        for &d in &current {
            for b in &buttons {
                let v = press2(d, b);
                if seen.insert(v) {
                    next.push(v);
                }
            }
        }
        seen.extend(&next);
        current = next;
    }
    Ok(seen.iter().sum::<u64>())
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
