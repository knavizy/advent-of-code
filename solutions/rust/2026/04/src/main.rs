/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 04
* Rust Solution
*
* Day 4: Perilous Pier
*
* https://adventofcode.com/2026/day/4
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::fmt::Display;

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let input: Vec<Vec<char>> = input_data
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect();
    let mut total = 0;
    for line in input.into_iter() {
        for n in 1..=line.len() {
            let grid: Vec<Vec<Option<char>>> = line
                .chunks(n)
                .map(|row| {
                    row.iter()
                        .map(|&c| if c == '?' { None } else { Some(c) })
                        .collect()
                })
                .collect();

            let valid = (0..n).all(|c| {
                let mut colors = grid.iter().filter_map(|row| {
                    row.get(c).copied().flatten()
                });

                match colors.next() {
                    Some(first) => colors.all(|color| color == first),
                    None => true,
                }
            });

            if valid {
                total += n;
                break;
            }
        }
    }
    Ok(total)
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let input: Vec<char> = input_data.lines().flat_map(str::chars).collect();
    let mut total = 0;
        for n in 1..=input.len() {
            let grid: Vec<Vec<Option<char>>> = input
                .chunks(n)
                .map(|row| {
                    row.iter()
                        .map(|&c| if c == '?' { None } else { Some(c) })
                        .collect()
                })
                .collect();

            let valid = (0..n).all(|c| {
                let mut colors = grid.iter().filter_map(|row| {
                    row.get(c).copied().flatten()
                });

                match colors.next() {
                    Some(first) => colors.all(|color| color == first),
                    None => true,
                }
            });

            if valid {
                total += n;
                break;
            }
        }
    Ok(total)
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
