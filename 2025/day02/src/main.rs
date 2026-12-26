use std::fs;

struct Range {
    lo: u64,
    hi: u64,
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("missing input.txt");

    let mut total_p1: u64 = 0;
    let mut total_p2: u64 = 0;

    for chunk in input.trim().split(',') {
        let range = process_range(chunk); // chunk looks like "1234-1444"

        for id in range.lo..=range.hi {
            let s = id.to_string();
            let size = s.len() as usize;

            let mut n: usize = 2;
            while n <= size {
                if size % n == 0 {
                    if is_invalid(&s, size, n){
                        total_p1 += id;
                        break;
                    }
                }

                n = n + 1;
            }

            if size % 2 == 0 {
                if is_invalid(&s, size, 2){
                    total_p2 += id;
                }
            }
        }
    }

    println!("Part 1: {total_p1} | Part 2: {total_p2}");
}

fn process_range(chunk: &str) -> Range {
    let r: Vec<u64> = chunk.split('-').map(|x| x.parse().unwrap()).collect();

    Range { lo: r[0], hi: r[1] }
}

fn is_invalid(s: &str, size: usize, n: usize) -> bool {
    // TODO(human): return true if `id` is some sequence of digits repeated
    // exactly twice. Invalid: 55, 6464, 123123, 1188511885.
    // Valid (return false): 101, 1001, 12, 222 (odd length can never qualify).
    return s == s.chars().take(size / n).collect::<String>().repeat(n);
}
