use std::fs;

fn main() {
    let contents = fs::read_to_string("src/input.txt").expect("file open error");
    let mut grid: Vec<Vec<char>> = Vec::new();
    for line in contents.trim().split_terminator('\n') {
        let line: Vec<char> = line.chars().collect();
        grid.push(line);
    }

    let part_a = part_a(&grid);
    println!("part A is {part_a}");

    let part_b = part_b(&grid);
    println!("part B is {part_b}");
}

fn part_a(grid: &[Vec<char>]) -> i32 {
    let height = grid.len();
    let width = grid[0].len();
    let max_square = height.min(width);

    let mut count = 0;
    for square in 2..=max_square {
        for r in 0..=height - square {
            for c in 0..=width - square {
                if grid[r][c] == '#'
                    && grid[r][c + square - 1] == '#'
                    && grid[r + square - 1][c + square - 1] == '#'
                    && grid[r + square - 1][c] == '#'
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part_b(grid: &[Vec<char>]) -> i32 {
    let height = grid.len();
    let width = grid[0].len();
    let max_square = height.min(width);

    let mut count = 0;
    for square in 2..=max_square {
        for offset in 0..square - 1 {
            for r in 0..=height - square {
                for c in offset..=width - square + offset {
                    if grid[r][c] != '#' {
                        continue;
                    }
                    if grid[r + offset][c + square - 1 - offset] == '#'
                        && grid[r + square - 1][c + square - 1 - 2 * offset] == '#'
                        && grid[r + square - 1 - offset][c - offset] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}
