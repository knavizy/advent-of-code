use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("missing input.txt");
    let mut total_p1: usize = 0;
    let mut total_p2: usize = 0;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let add_p1 = best_joltage(line, 12);
        let add_p2 = best_joltage(line, 2);

        total_p1 += add_p1;
        total_p2 += add_p2;
        println!("{line} | {add_p1} | {total_p1}   |   {add_p2} | {total_p2}")
    }

    println!("\nPart 1: {total_p1} | Part 2: {total_p2}");
}

/// Turn on exactly two batteries in `bank` (keeping their original order)
/// to form a two-digit number `10 * tens + units`, and return the largest
/// such number the bank can produce.
fn best_joltage(bank: &str, n: usize) -> usize {
    // Parse the bank into its digit values, e.g. "8191" -> [8, 1, 9, 1].
    let digits: Vec<u8> = bank
        .chars()
        .map(|c| c.to_digit(10).expect("bank should be all digits") as u8)
        .collect();

    let mut best_digits: Vec<u8> = vec![];

    'outer: for digit in digits {
        // OUTLINE
        //
        // match operation {
        //     push => {
        //         add digit to end of best_digits, and store the index (i) it was added to, to a
        //         priortiy queue sorted in ascending order based on the value of the digit stored
        //         in that index.
        //     },
        //     replace => {
        //         (go through best_digits, and remove the largest index that is procded by a
        //         larger number AND push digit onto best_digits) OR (replace the last index of best_digits if it is less than digit)
        //     }
        // }
        //
        // push to make the best_digits buffer on size n, then replace until the bank is empty

        if best_digits.len() < n {
            best_digits.push(digit);
            continue 'outer;
        }

        for i in 0..(n - 1) {
            if best_digits[i] < best_digits[i + 1] {
                best_digits.remove(i);
                best_digits.push(digit);
                continue 'outer;
            }
        }

        if digit > best_digits[n - 1] {
            best_digits[n - 1] = digit
        }
    }

    let mut total: usize = 0;
    for i in 0..n {
        total = (total * 10) + best_digits[i] as usize;
    }
    total
}
