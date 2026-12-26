use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("missing input.txt");

    println!("{}", solve1(&input));
    println!("{}", solve2(&input));
}

fn solve1(input: &str) -> u64 {
    let mut grand_total: u64 = 0;

    for i in 0..operations.len() {
        let mut total = numbers[0][i];

        match operations[i] {
            '*' => {
                for num in &numbers[1..] {
                    total *= num[i];
                }
            }
            '+' => {
                for num in &numbers[1..] {
                    total += num[i];
                }
            }
            _ => (),
        }
        grand_total += total;
    }
    grand_total
}

fn solve2(input: &str) -> u64 {
    let mut grand_total: u64 = 0;

    for i in 0..operations.len() { // each set of numbers and operations
        let mut total = 0;
        let n1 = numbers[0][i];
        let n2 = numbers[1][i];
        let n3 = numbers[2][i];
        let mut n = [0; 3];

        for j in (0..3).rev() { // each number in a set
            for k in 0..3 { // each digit in number
                n[k] *= 10;

                let val = numbers[j][k];
                let digit_place = 10_u64.pow(j)
                let digit = val
                n[k] += 
            }
        }


        match operations[i] {
            '*' => {
                for num in &numbers[1..] {
                    total *= num[i];
                }
            }
            '+' => {
                for num in &numbers[1..] {
                    total += num[i];
                }
            }
            _ => (),
        }

        grand_total += total;
    }
    grand_total
}

fn parse1(input: &str) -> (Vec<char>, Vec<Vec<u64>>) {
    let worksheet: Vec<&str> = input.lines().collect();
    let (operations_row, number_rows) = worksheet.split_last().expect("worksheet is empty");

    let numbers_int: Vec<Vec<u64>> = number_rows
        .iter()
        .map(|row| {
            row.split_whitespace()
                .map(|num| num.parse::<u64>().expect("invalid number"))
                .collect()
        })
        .collect();

    let operations: Vec<char> = operations_row
        .split_whitespace()
        .map(|operation| operation.chars().next().unwrap())
        .collect();

    (operations, numbers_int)
}

fn parse2(input: &str) -> (Vec<char>, Vec<Vec<char>>) {
    let worksheet: Vec<&str> = input.lines().collect();
    let (operations_row, number_rows) = worksheet.split_last().expect("worksheet is empty");

    let numbers_int: Vec<Vec<char>> = number_rows
        .iter()
        .map(|row| {
            row.iter().rev()
                .map(|x| x.parse::<char>().expect("invalid character"))
                .collect()
        })
        .collect();

    let operations: Vec<char> = operations_row
        .split_whitespace()
        .map(|operation| operation.chars().next().unwrap())
        .collect();

    (operations, numbers_int)

}
