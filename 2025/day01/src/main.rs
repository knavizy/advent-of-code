// Advent of Code 2025 - Day 1
//
// Run with:  cargo run --bin day01
// Paste your puzzle input into  inputs/day01.txt

use std::fs;
enum Direction {
    L,
    R,
}

struct Turn {
    direction: Direction,
    amount: i16,
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read input.txt");

    println!("===================================");
    println!("{input}");
    println!("===================================");
    let turns: Vec<Turn> = parse_input_lines(&input);
    let sol = solutions(turns);

    println!("Part 1: {} | Part 2: {}", sol.0, sol.1);
}

fn solutions(turns: Vec<Turn>) -> (i16, i16) {
    // TODO: solve part 2
    let mut dial: i16 = 50;
    let mut ctr1: i16 = 0;
    let mut ctr2: i16 = 0;

    for turn in turns {
        let result = spin(dial, turn.amount);
        dial = result.0;
        ctr2 += result.1;
        if dial == 0 {
            ctr1 += 1
        }
    }

    (ctr1, ctr2)
}

fn spin(dial: i16, amount: i16) -> (i16, i16) {
    let new_dial = dial + amount;

    let mut rev: i16 = (new_dial / 100).abs();

    if dial != 0 && new_dial <= 0 {
        rev += 1
    };

    (new_dial.rem_euclid(100), rev)
}

fn parse_input_lines(input: &str) -> Vec<Turn> {
    let mut turns = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        match line.chars().next().expect("empty line") {
            'L' => turns.push(Turn {
                direction: Direction::L,
                amount: line[1..].parse().expect("expected a positive integer"),
            }),
            'R' => turns.push(Turn {
                direction: Direction::R,
                amount: -line[1..]
                    .parse::<i16>()
                    .expect("expected a positive integer"),
            }),
            _ => break,
        };
    }

    turns
}

// fn shift_left(dial: i16, amount: i16) -> i16 {
//     let new_dial = if dial == 0 {
//         100 - amount
//     } else {
//         dial - amount
//     };
//
//     let p2_ctr: i16 = (new_dial.abs() / 100) + 1;
//
//     new_dial + (p2_ctr * 100)
// }
//
// fn shift_right(dial: i16, amount: i16) -> i16 {
//     let new_dial = dial + amount;
//
//     let p2_ctr: i16 = new_dial / 100;
//
//     new_dial - (p2_ctr * 100)
// }
