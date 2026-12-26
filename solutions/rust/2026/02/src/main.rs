/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 02
* Rust Solution
*
* Day 2: Fulminating Farmland
*
* https://adventofcode.com/2026/day/2
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::fmt::Display;
use std::collections::HashMap;

fn color_index(c: char) -> usize {
    match c {
        'r' => 0, 'o' => 1, 'y' => 2,
        'g' => 3, 'b' => 4, 'v' => 5,
        _ => panic!("unexpected color {c:?}"),
    }
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut pos = 0; // start on red
    let mut total = 0;

    for c in input_data.trim().chars() {
        let next = color_index(c);
        total += (next + 5 - pos) % 6 + 1;
        pos = next;
    }
    Ok(total)
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut mp = HashMap::new();
    let mut count = 0;
    let mut total = 0;
    let mut pos = 0;
    let mut next;

    for c in input_data.trim().chars() {
        *mp.entry(color_index(c)).or_insert(0) += 1;
        count += 1;
    }

    while count > 0 {
        next = (pos + 1) % 6;
        while mp.get(&next).copied().unwrap_or(0) == 0 {
            next = (next + 5) % 6;
        }
        total += (next + 5 - pos) % 6 + 1;
        *mp.get_mut(&next).unwrap() -= 1;
        pos = next;
        count -= 1;
    }

    Ok(total)
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
