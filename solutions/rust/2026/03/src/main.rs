/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 03
* Rust Solution
*
* Day 3: Foggy Forest
*
* https://adventofcode.com/2026/day/3
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::{cmp::min, fmt::Display};

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let grid: Vec<Vec<bool>> = input_data
        .lines()
        .map(|line| line.bytes().map(|b| b == b'#').collect())
        .collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut count = 0;

    for n in 1..min(rows, cols) {
        for r in 0..(rows - n) {
            for c in 0..(cols - n) {
                if grid[r][c] && grid[r + n][c] && grid[r][c + n] && grid[r + n][c + n] {
                    count += 1;
                }
            }
        }
    }

    Ok(count)
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let grid: Vec<Vec<bool>> = input_data
        .lines()
        .map(|line| line.bytes().map(|b| b == b'#').collect())
        .collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut count = 0;

    for n in 1..min(rows, cols) {
        for r in 0..(rows - n) {
            for c in 0..(cols - n) {
                for b in 0..n {
                    let a = n - b;
                    if grid[r][c + b] && grid[r + b][c + n] && grid[r + n][c + a] && grid[r + a][c] {
                        count += 1;
                    }
                }
            }
        }
    }

    Ok(count)
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
