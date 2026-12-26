/*
* ElfScript Brigade
*
* Advent Of Code 2026 Day 06
* Rust Solution
*
* Day 6: Obscured Airfield
*
* https://adventofcode.com/2026/day/6
*
*/

use esb_fireplace::{FireplaceError, FireplaceResult};

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

fn parse(input_data: &str) -> HashMap<usize, HashSet<usize>> {
    let mut adj: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in input_data.lines() {
        let (from, rest) = line.split_once('-').unwrap();
        let u: usize = from.parse().unwrap();
        for n in rest.split(',') {
            let v: usize = n.parse().unwrap();
            adj.entry(u).or_default().insert(v);
            adj.entry(v).or_default().insert(u);
        }
    }
    adj
}

fn bfs(adj: &HashMap<usize, HashSet<usize>>, start: usize) -> Vec<usize> {
    let max_id = *adj.keys().max().unwrap();
    let mut dist: Vec<usize> = vec![usize::MAX; max_id + 1];
    dist[start] = 0;

    let mut q: VecDeque<usize> = VecDeque::from([start]);
    while let Some(light) = q.pop_front() {
        for &neighbor in &adj[&light] {
            if dist[neighbor] == usize::MAX {
                dist[neighbor] = dist[light] + 1;
                q.push_back(neighbor);
            }
        }
    }
    dist
}

fn solve_pt1(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let mut adj: HashMap<usize, HashSet<usize>> = parse(input_data);

    while adj.len() > 1 {
        let ring: Vec<usize> = adj
            .iter()
            .filter(|(_, neighbors)| neighbors.len() < 4)
            .map(|(&id, _)| id)
            .collect();

        for id in &ring {
            let neighbors = adj.remove(id).unwrap();
            for n in neighbors {
                if let Some(set) = adj.get_mut(&n) {
                    set.remove(id);
                }
            }
        }
    }

    Ok(*adj.keys().next().unwrap())
}

fn solve_pt2(input_data: &str, _args: Vec<String>) -> FireplaceResult<impl Display> {
    let adj: HashMap<usize, HashSet<usize>> = parse(input_data);
    let mut corners = adj
        .iter()
        .filter(|(_, ns)| ns.len() == 2)
        .map(|(&id, _)| id);
    let a: usize = corners.next().unwrap();
    let da = bfs(&adj, a);

    let b: usize = corners.min_by_key(|&c| da[c]).unwrap();
    let db = bfs(&adj, b);

    let side = da[b];
    let mut cord: HashMap<usize, (usize, usize)> = HashMap::new();
    for &id in adj.keys() {
        let row = (da[id] + db[id] - side) / 2;
        let col = (da[id] + side - db[id]) / 2;
        cord.insert(id, (row, col));
    }

    let flip = |(r, c): (usize, usize)| (r, side - c);
    let rot = |(r, c): (usize, usize)| (c, side - r);
    let gap = |from: (usize, usize), to: (usize, usize)| {
        (to.0 as isize - from.0 as isize, to.1 as isize - from.1 as isize)
    };

    for mirrored in [false, true] {
        let mut p = [cord[&1], cord[&2], cord[&3], cord[&2026]];
        if mirrored {
            p = p.map(flip);
        }
        for _turn in 0..4 {
            if gap(p[0], p[1]) == (29 - 47, 59 - 30) && gap(p[0], p[2]) == (56 - 47, 35 - 30) {
                let (dr, dc) = gap(p[0], p[3]);
                let row = 47 + dr;
                let col = 30 + dc;
                return Ok(format!("{row},{col}"));
            }
            p = p.map(rot);
        }
    }
    panic!("no orientation matched")
}

fn main() -> Result<(), FireplaceError> {
    // 🎅🎄❄️☃️🎁🦌
    // Bright christmas lights HERE
    esb_fireplace::v1_run(solve_pt1, solve_pt2)?;
    Ok(())
}
