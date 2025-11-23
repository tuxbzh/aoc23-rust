use pathfinding::prelude::Matrix;

fn find_vertical_sym(pattern: &Matrix<char>, part2: bool) -> usize {
    'ext: for c in 1..pattern.columns {
        let s = std::cmp::min(c, pattern.columns - c);
        let mut d = false;
        for cc in 0..s {
            for l in 0..pattern.rows {
                if pattern[(l, c - cc - 1)] != pattern[(l, c + cc)] {
                    if d || !part2 {
                        continue 'ext;
                    } else {
                        d = true;
                    }
                }
            }
        }
        if d || !part2 {
            return c;
        }
    }
    0
}

fn solve(pattern: &Matrix<char>, part2: bool) -> usize {
    find_vertical_sym(pattern, part2) + 100 * find_vertical_sym(&pattern.transposed(), part2)
}

fn part1(puzzle: &[Matrix<char>]) -> usize {
    puzzle.iter().map(|p| solve(p, false)).sum()
}

fn part2(puzzle: &[Matrix<char>]) -> usize {
    puzzle.iter().map(|p| solve(p, true)).sum()
}

fn parse(s: &str) -> Vec<Matrix<char>> {
    s.split("\n\n")
        .map(|p| Matrix::from_rows(p.lines().map(|l| l.chars())).unwrap())
        .collect()
}

fn main() {
    let puzzle = parse(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
