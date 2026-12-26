use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("missing input.txt");
    let directions: [(isize, isize); 8] = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    let mut grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let mut sum = 0;

    loop {
        let mut loop_count = 0;

        for row in 0..rows {
            for col in 0..cols {
                if grid[row][col] != '@' {
                    continue;
                }

                let mut neighbor_count = 0;

                for (dr, dc) in directions {
                    let nr = row as isize + dr;
                    let nc = col as isize + dc;

                    if nr >= 0
                        && nr < rows as isize
                        && nc >= 0
                        && nc < cols as isize
                        && grid[nr as usize][nc as usize] == '@'
                    {
                        neighbor_count += 1;
                    }
                }

                if neighbor_count < 4 {
                    loop_count += 1;
                    grid[row][col] = '.';
                }
            }
        }

        if loop_count == 0 {
            break;
        }

        sum += loop_count;
    }

    println!("{sum}");
}
