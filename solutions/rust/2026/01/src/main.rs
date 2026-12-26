/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 01
* Rust Solution
*
* Day 1: Dusty Shed
*
* https://adventofcode.com/2026/day/1
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::fmt::Display;
use std::collections::HashMap;

fn solve1(input_data: &str) -> u64 {
    let mut mp = HashMap::new();
    let mut top: Vec<(u64, u64)> = Vec::new();
    
    for id in input_data.lines().map(|x| x.parse::<u64>().unwrap()){
        *mp.entry(id).or_insert(0) += 1;
    }

    let mut v: Vec<_> = mp.into_iter().collect();
    v.sort_unstable_by_key(|&(_, c)| std::cmp::Reverse(c));
    v.iter().take(3).map(|&(id, _)| id).product::<u64>()
}

fn solve2(input_data: &str) -> u64 {
    let mut mp = HashMap::new();
    let mut top: Vec<(u64, u64)> = Vec::new();
    
    for id in input_data.lines().map(|x| x.parse::<u64>().unwrap()){
        *mp.entry(id).or_insert(0) += 1;
    }

    let mut v: Vec<_> = mp.into_iter().collect();
    v.sort_unstable_by_key(|&(_, c)| c);
    v.iter().take(3).map(|&(id, _)| id).product::<u64>()
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    Ok(solve1(input_data))
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    Ok(solve2(input_data))
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
