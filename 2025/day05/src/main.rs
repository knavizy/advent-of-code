use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("missing input.txt");

    let (ranges_input, ids_input) = input.split_once("\n\n").unwrap();

    let ranges: Vec<(u64, u64)> = ranges_input
        .lines()
        .map(|line| {
            let (start, end) = line.split_once('-').unwrap();
            (start.parse::<u64>().unwrap(), end.parse::<u64>().unwrap())
        })
        .collect();

    let ids: Vec<u64> = ids_input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect();

    let mut counter = 0;

    for id in ids {
        for &(start, end) in &ranges {
            if id >= start && id <= end {
                counter += 1;
                break;
            }
        }
    }

    println!("Part 1: {counter}");

    let mut ranges = ranges;
    ranges.sort_by_key(|range| range.0);

    let mut counter2: u64 = 0;
    let mut current = ranges[0];

    for &(start, end) in &ranges[1..] {
        if start <= current.1.saturating_add(1) {
            current.1 = current.1.max(end);
        } else {
            counter2 += current.1 - current.0 + 1;
            current = (start, end);
        }
    }

    counter2 += current.1 - current.0 + 1;

    println!("Part 2: {counter2}");
}
