/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 08
* Rust Solution
*
* Day 8: Word Pass
*
* https://adventofcode.com/2026/day/8
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::{collections::VecDeque, fmt::Display};

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut input = input_data.lines().into_iter();

    let mut password: VecDeque<char> = input
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .chars()
        .collect();
    let start = input
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = input
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let mut i = 0;
    let mut k = 1;
    while password.len() < start + length {
        let mut q: VecDeque<char> = VecDeque::with_capacity(i + k);
        for j in 0..k {
            q.push_back(password[i + j]);
        }
        for value in q.into_iter().rev() {
            password.push_back(value);
        }
        i += 1;
        k += 1;
    }

    let ans: String = password.range((start - 1)..(start + length - 1)).collect();
    Ok(ans)
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut input = input_data.lines().into_iter();

    let mut password: VecDeque<char> = input
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .chars()
        .collect();
    let start = input
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = input
        .next()
        .unwrap()
        .split_whitespace()
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let begin = start - 1 + 100_000_000_000_000;
    let end = begin + length;

    let mut ans = String::new();

    for mut index in begin..end {
        while index >= password.len() {
            // Position relative to the appended characters
            let p = index - password.len();

            // Determine which step generated this character
            let k = ((8 * p + 1).isqrt() + 1) / 2;

            // Position within that step's appended block
            let offset = p - k * (k - 1) / 2;

            // Trace backwards through the reversed copy
            index = 2 * (k - 1) - offset;
        }

        ans.push(password[index]);
    }

    Ok(ans)
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
