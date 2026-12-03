use std::fs;

fn main() {
    let contents = fs::read_to_string("src/input.txt").expect("file open error");
    let grid: Vec<Vec<char>> = contents
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let part_a = part_a(&grid);
    println!("part A is {part_a}");

    let part_b = part_b(&grid);
    println!("part B is {part_b}");
}

fn square_coords(
    anchor: (usize, usize),
    size: usize,
    offset: usize,
    bounds: (usize, usize),
) -> Option<[(usize, usize); 3]> {
    if anchor.1 < offset
        || anchor.0 + size > bounds.0
        || anchor.1 + size - offset > bounds.1
        || anchor.1 + size <= 2 * offset
    {
        return None;
    }
    let tr = (anchor.0 + offset, anchor.1 + size - 1 - offset);
    let br = (anchor.0 + size - 1, anchor.1 + size - 1 - 2 * offset);
    let bl = (anchor.0 + size - 1 - offset, anchor.1 - offset);
    Some([tr, br, bl])
}

fn part_a(grid: &[Vec<char>]) -> i32 {
    let height = grid.len();
    let width = grid.first().map_or(0, Vec::len);
    let max_square = height.min(width);

    let mut count = 0;
    for square in 2..=max_square {
        for r in 0..=height - square {
            for c in 0..=width - square {
                if grid[r][c] != '#' {
                    continue;
                }
                if square_coords((r, c), square, 0, (height, width))
                    .is_some_and(|coords| coords.iter().all(|&(r1, c1)| grid[r1][c1] == '#'))
                {
                    count += 1
                }
            }
        }
    }

    count
}

fn part_b(grid: &[Vec<char>]) -> i32 {
    let height = grid.len();
    let width = grid.first().map_or(0, Vec::len);
    let max_square = height.min(width);

    let mut count = 0;
    for square in 2..=max_square {
        for offset in 0..square - 1 {
            for r in 0..=height - square {
                for c in 0..width {
                    if grid[r][c] != '#' {
                        continue;
                    }
                    if square_coords((r, c), square, offset, (height, width))
                        .is_some_and(|coords| coords.iter().all(|&(r1, c1)| grid[r1][c1] == '#'))
                    {
                        count += 1
                    }
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod test {
    use std::fs;

    use crate::{part_a, part_b, square_coords};

    const EXAMPLE1: &str = r#"
#######
#######
#######
#######
#######
#######
#######
"#;

    const EXAMPLE2: &str = r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#;

    fn parse_grid(contents: &str) -> Vec<Vec<char>> {
        contents
            .trim()
            .lines()
            .map(|line| line.chars().collect())
            .collect()
    }

    fn input_grid(filename: &str) -> Vec<Vec<char>> {
        let contents = fs::read_to_string(filename).expect("file open error");
        parse_grid(&contents)
    }

    #[test]
    fn part_a_real() {
        let grid = input_grid("src/input.txt");
        assert_eq!(384, part_a(&grid))
    }

    #[test]
    fn part_b_real() {
        let grid = input_grid("src/input.txt");
        assert_eq!(1785, part_b(&grid))
    }

    #[test]
    fn example_1() {
        let grid = parse_grid(EXAMPLE1);
        assert_eq!(91, part_a(&grid));
        assert_eq!(196, part_b(&grid));
    }

    #[test]
    fn example_2() {
        let grid = parse_grid(EXAMPLE2);
        assert_eq!(1, part_a(&grid));
        assert_eq!(5, part_b(&grid));
    }

    #[test]
    fn test_square_coords() {
        let val = square_coords((0, 4), 7, 4, (7, 7));
        let val = val.expect("should have returned something");
        assert_eq!(val, [(4, 6), (6, 2), (2, 0)]);
    }
}
