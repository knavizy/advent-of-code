/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 10
* Rust Solution
*
* Day 10: Icy Expanse
*
* https://adventofcode.com/2026/day/10
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fmt::Display,
};

type Point = (usize, usize);
type State = Vec<Point>;

fn heuristic(state: &[Point], distances: &[Vec<usize>]) -> usize {
    state.iter().map(|&(i, j)| distances[i][j]).max().unwrap()
}

fn move_robots(maze: &[Vec<char>], state: &[Point], direction: (isize, isize)) -> State {
    state
        .iter()
        .map(|&(i, j)| {
            let row = i.checked_add_signed(direction.0).unwrap();
            let col = j.checked_add_signed(direction.1).unwrap();

            if maze[row][col] != '#' {
                (row, col)
            } else {
                (i, j)
            }
        })
        .collect()
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut product = 1u128;
    for group in input_data.trim().split("\n\n") {
        let mut instructions = 0;
        let maze: Vec<Vec<char>> = group.lines().map(|row| row.chars().collect()).collect();
        let mut visited: HashSet<Point> = HashSet::new();
        let mut q: VecDeque<(Point, usize)> = VecDeque::new();

        for (i, line) in maze.iter().enumerate() {
            for (j, &c) in line.iter().enumerate() {
                if c == '@' {
                    q.push_back(((i, j), 0));
                    visited.insert((i, j));
                }
            }
        }

        while let Some(((i, j), dist)) = q.pop_front() {
            if maze[i][j] == 'S' {
                instructions += dist;
                continue;
            }

            for (row, col) in [(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)] {
                if maze[row][col] != '#' && visited.insert((row, col)) {
                    q.push_back(((row, col), dist + 1));
                }
            }
        }
        product *= instructions as u128;
    }
    Ok(product)
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut product = 1u128;
    for group in input_data.trim().split("\n\n") {
        let maze: Vec<Vec<char>> = group.lines().map(|row| row.chars().collect()).collect();
        let mut robots: State = Vec::new();
        let mut best: HashMap<State, usize> = HashMap::new();
        let mut q: BinaryHeap<Reverse<(usize, usize, State)>> = BinaryHeap::new();
        let mut distances = vec![vec![usize::MAX; maze[0].len()]; maze.len()];
        let mut bfs: VecDeque<Point> = VecDeque::new();

        for (i, line) in maze.iter().enumerate() {
            for (j, &c) in line.iter().enumerate() {
                if c == '@' {
                    robots.push((i, j));
                }

                if c == 'S' {
                    distances[i][j] = 0;
                    bfs.push_back((i, j));
                }
            }
        }

        let h = heuristic(&robots, &distances);
        best.insert(robots.clone(), 0);
        q.push(Reverse((h, 0, robots)));

        let mut visited: HashSet<Point> = HashSet::new();

        while let Some((i, j)) = bfs.pop_front() {
            for (row, col) in [(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)] {
                if maze[row][col] != '#' && visited.insert((row, col)) {
                    distances[row][col] = distances[i][j] + 1;
                    bfs.push_back((row, col));
                }
            }
        }

        while let Some(Reverse((_, dist, state))) = q.pop() {
            if dist > best[&state] {
                continue;
            } else if state.iter().all(|&(i, j)| maze[i][j] == 'S') {
                product *= dist as u128;
                break;
            }

            for direction in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let next_state = move_robots(&maze, &state, direction);
                let next_dist = dist + 1;

                if next_dist < *best.get(&next_state).unwrap_or(&usize::MAX) {
                    best.insert(next_state.clone(), next_dist);

                    let h = heuristic(&next_state, &distances);

                    q.push(Reverse((next_dist + h, next_dist, next_state)));
                }
            }
        }
    }
    Ok(product)
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
