/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 07
* Rust Solution
*
* Day 7: Lava Flows
*
* https://adventofcode.com/2026/day/7
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::{
    collections::{HashMap, VecDeque},
    fmt::Display,
};

#[derive(Clone, Copy)]
enum Rule<'a> {
    From(&'a str, (i32, i32), &'a str),
    Between(&'a str, &'a str, &'a str),
}

fn add_midpoint_links<'a>(q: &mut VecDeque<Rule<'a>>) {
    let mut offsets = HashMap::new();
    let mut mids = Vec::new();

    for &rule in q.iter() {
        match rule {
            Rule::From(a, (dx, dy), b) => {
                offsets.insert((a, b), (dx, dy));
                offsets.insert((b, a), (-dx, -dy));
            }
            Rule::Between(m, a, b) => mids.push((m, a, b)),
        }
    }

    for (i, &(m, a, b)) in mids.iter().enumerate() {
        for &(n, u, v) in &mids[i + 1..] {
            // Either endpoint of the second clue could correspond to A.
            for (c, d) in [(u, v), (v, u)] {
                // 2M = A + B and 2N = C + D.
                if m == n && a == c {
                    q.push_back(Rule::From(b, (0, 0), d));
                }
                if m == n && b == d {
                    q.push_back(Rule::From(a, (0, 0), c));
                }
                if a == c && b == d {
                    q.push_back(Rule::From(m, (0, 0), n));
                }

                // Translating both endpoints by the same vector translates
                // their midpoint by that vector too.
                if let (Some(&left), Some(&right)) =
                    (offsets.get(&(a, c)), offsets.get(&(b, d)))
                {
                    if left == right {
                        q.push_back(Rule::From(m, left, n));
                    }
                }
            }
        }
    }
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut cords: HashMap<&str, (i32, i32)> = HashMap::new();
    let mut q: VecDeque<Rule> = VecDeque::new();

    for line in input_data.lines() {
        let parts: Vec<_> = line.split([' ', ',']).collect();
        match parts.as_slice() {
            &[name, "is", "at", x, y] => {
                let x = x.parse::<i32>().unwrap();
                let y = y.parse::<i32>().unwrap();
                cords.insert(name, (x, y));
            }

            &[name, "is", dx, dy, "from", other] => {
                let dx = dx.parse::<i32>().unwrap();
                let dy = dy.parse::<i32>().unwrap();
                if cords.contains_key(other) {
                    let (x, y) = &cords[other];
                    cords.insert(name, (x + dx, y + dy));
                } else {
                    q.push_back(Rule::From(name, (dx, dy), other));
                }
            }

            &[name, "is", "between", p1, "and", p2] => {
                if cords.contains_key(p1) && cords.contains_key(p2) {
                    let (x1, y1) = &cords[p1];
                    let (x2, y2) = &cords[p2];
                    cords.insert(name, ((x1 + x2) / 2, (y1 + y2) / 2));
                } else {
                    q.push_back(Rule::Between(name, p1, p2));
                }
            }

            _ => panic!("Unexpected input: {line}"),
        }
    }

    while !cords.contains_key("SHOVEL") {
        let before = q.len();

        for _ in 0..before {
            let rule = q.pop_front().unwrap();
            match rule {
                Rule::From(name, (dx, dy), other) => {
                    if cords.contains_key(other) {
                        let (x, y) = &cords[other];
                        cords.insert(name, (x + dx, y + dy));
                    } else if cords.contains_key(name) {
                        let (x, y) = &cords[name];
                        cords.insert(other, (x - dx, y - dy));
                    } else {
                        q.push_back(rule);
                    }
                },

                Rule::Between(name, p1, p2) => {
                    if cords.contains_key(p1) && cords.contains_key(p2) {
                        let (x1, y1) = &cords[p1];
                        let (x2, y2) = &cords[p2];
                        cords.insert(&name, ((x1 + x2) / 2, (y1 + y2) / 2));
                    } else {
                        q.push_back(rule);
                    }
                }
            }
        }

        if q.len() == before {
            panic!("No progress made. Cannot resolve SHOVEL.");
        }
    }

    let (x, y) = cords["SHOVEL"];
    Ok(format!("{x},{y}"))
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut cords: HashMap<&str, (i32, i32)> = HashMap::new();
    let mut q: VecDeque<Rule> = VecDeque::new();

    for line in input_data.lines() {
        let parts: Vec<_> = line.split([' ', ',']).collect();
        match parts.as_slice() {
            &[name, "is", "at", x, y] => {
                let x = x.parse::<i32>().unwrap();
                let y = y.parse::<i32>().unwrap();
                cords.insert(name, (x, y));
            }

            &[name, "is", dx, dy, "from", other] => {
                let dx = dx.parse::<i32>().unwrap();
                let dy = dy.parse::<i32>().unwrap();
                if cords.contains_key(other) {
                    let (x, y) = &cords[other];
                    cords.insert(name, (x + dx, y + dy));
                } else {
                    q.push_back(Rule::From(name, (dx, dy), other));
                }
            }

            &[name, "is", "between", p1, "and", p2] => {
                if cords.contains_key(p1) && cords.contains_key(p2) {
                    let (x1, y1) = &cords[p1];
                    let (x2, y2) = &cords[p2];
                    cords.insert(name, ((x1 + x2) / 2, (y1 + y2) / 2));
                } else {
                    q.push_back(Rule::Between(name, p1, p2));
                }
            }

            _ => panic!("Unexpected input: {line}"),
        }
    }

    add_midpoint_links(&mut q);

    while !cords.contains_key("X") {
        let before = q.len();

        for _ in 0..before {
            let rule = q.pop_front().unwrap();
            match rule {
                Rule::From(name, (dx, dy), other) => {
                    if cords.contains_key(other) {
                        let (x, y) = &cords[other];
                        cords.insert(name, (x + dx, y + dy));
                    } else if cords.contains_key(name) {
                        let (x, y) = &cords[name];
                        cords.insert(other, (x - dx, y - dy));
                    } else {
                        q.push_back(rule);
                    }
                },

                Rule::Between(name, p1, p2) => {
                    if cords.contains_key(p1) && cords.contains_key(p2) {
                        let (x1, y1) = &cords[p1];
                        let (x2, y2) = &cords[p2];
                        cords.insert(&name, ((x1 + x2) / 2, (y1 + y2) / 2));
                    } else if cords.contains_key(name) && cords.contains_key(p1) {
                        let (x1, y1) = &cords[name];
                        let (x2, y2) = &cords[p1];
                        cords.insert(p2, (x1 * 2 - x2, y1 * 2 - y2));
                    } else if cords.contains_key(name) && cords.contains_key(p2) {
                        let (x1, y1) = &cords[name];
                        let (x2, y2) = &cords[p2];
                        cords.insert(p1, (x1 * 2 - x2, y1 * 2 - y2));
                    } else {
                        q.push_back(rule);
                    }
                }
            }
        }

        if q.len() == before {
            panic!("No progress made. Cannot resolve X.");
        }
    }

    let (x, y) = cords["X"];
    Ok(format!("{x},{y}"))
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
