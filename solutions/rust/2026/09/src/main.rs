/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 09
* Rust Solution
*
* Day 9: Peaceful Parlor
*
* https://adventofcode.com/2026/day/9
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::fmt::Display;

type Point = (usize, usize);

fn parse_input(input_data: &str) -> Vec<Vec<char>> {
    let n: usize = input_data.lines().count();
    let mut board = vec![vec!['#'; n + 2]; n + 2];

    let mut i = 0;
    for line in input_data.lines() {
        i += 1;
        let mut j = 1;
        for char in line.chars() {
            board[i][j] = char;
            j += 1;
        }
    }
    board
}

fn deduce(board: &mut Vec<Vec<char>>) {
    let n = board.len() - 2;
    loop {
        let mut changed = false;

        for i in 1..=n {
            for j in 1..=n {
                if board[i][j] != '.' {
                    continue;
                }

                let mut open_sides: u8 = 0;
                let mut blocked_sides: u8 = 0;

                match board[i - 1][j] {
                    '|' | 'F' | '7' => open_sides |= 0b1000,
                    '.' => {}
                    _ => blocked_sides |= 0b1000,
                }

                match board[i + 1][j] {
                    '|' | 'J' | 'L' => open_sides |= 0b0100,
                    '.' => {}
                    _ => blocked_sides |= 0b0100,
                }

                match board[i][j - 1] {
                    '-' | 'F' | 'L' => open_sides |= 0b0010,
                    '.' => {}
                    _ => blocked_sides |= 0b0010,
                }

                match board[i][j + 1] {
                    '-' | 'J' | '7' => open_sides |= 0b0001,
                    '.' => {}
                    _ => blocked_sides |= 0b0001,
                }

                if blocked_sides.count_ones() == 2 {
                    open_sides = blocked_sides ^ 0b1111;
                }

                if open_sides.count_ones() == 2 {
                    board[i][j] = match open_sides {
                        0b1100 => '|',
                        0b0011 => '-',
                        0b0101 => 'F',
                        0b0110 => '7',
                        0b1001 => 'L',
                        0b1010 => 'J',
                        _ => unreachable!(),
                    };
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut board = parse_input(input_data);
    deduce(&mut board);

    let mut print_time: usize = 0;
    for i in 1..(board.len() - 1) {
        for j in 1..=(board.len() - 1) {
            print_time += (i + 1000 * (j - 1)) * match board[i][j] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            }
        }
    }

    Ok(print_time)
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    Ok("December")
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
