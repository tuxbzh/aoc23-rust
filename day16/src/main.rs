use std::usize;

use pathfinding::matrix::Matrix;

fn process_beam(
    puzzle: &Matrix<char>,
    state: &mut Matrix<(bool, bool, bool, bool)>, // T->B, B->T, L->R, R->L
    pos: (usize, usize),
    dir: (isize, isize),
) {
    if !puzzle.within_bounds(pos) {
        return;
    }
    match (dir, state[pos]) {
        ((1, 0), (true, _, _, _)) => return, // From Top to Bottom
        ((1, 0), _) => state[pos].0 = true,
        ((-1, 0), (_, true, _, _)) => return, // From Bottom to Top
        ((-1, 0), _) => state[pos].1 = true,
        ((0, 1), (_, _, true, _)) => return, // From Left to Right
        ((0, 1), _) => state[pos].2 = true,
        ((0, -1), (_, _, _, true)) => return, // From Right to Left
        ((0, -1), _) => state[pos].3 = true,
        _ => unreachable!(),
    }

    if puzzle[pos] == '.' || puzzle[pos] == '/' || puzzle[pos] == '\\' {
        let next_dir = match (puzzle[pos], dir) {
            ('.', _) => dir,
            ('/', (1, 0)) => (0, -1),
            ('/', (-1, 0)) => (0, 1),
            ('/', (0, 1)) => (-1, 0),
            ('/', (0, -1)) => (1, 0),
            ('\\', (1, 0)) => (0, 1),
            ('\\', (-1, 0)) => (0, -1),
            ('\\', (0, 1)) => (1, 0),
            ('\\', (0, -1)) => (-1, 0),
            _ => unreachable!(),
        };
        if let Some(next_pos) = puzzle.move_in_direction(pos, next_dir) {
            process_beam(puzzle, state, next_pos, next_dir);
        }
    } else {
        match (puzzle[pos], dir) {
            ('-', (0, _)) => {
                if let Some(next_pos) = puzzle.move_in_direction(pos, dir) {
                    process_beam(puzzle, state, next_pos, dir)
                }
            }
            ('-', (_, 0)) => {
                if let Some(next_pos) = puzzle.move_in_direction(pos, (0, -1)) {
                    process_beam(puzzle, state, next_pos, (0, -1))
                }
                if let Some(next_pos) = puzzle.move_in_direction(pos, (0, 1)) {
                    process_beam(puzzle, state, next_pos, (0, 1))
                }
            }
            ('|', (_, 0)) => {
                if let Some(next_pos) = puzzle.move_in_direction(pos, dir) {
                    process_beam(puzzle, state, next_pos, dir)
                }
            }
            ('|', (0, _)) => {
                if let Some(next_pos) = puzzle.move_in_direction(pos, (1, 0)) {
                    process_beam(puzzle, state, next_pos, (1, 0))
                }
                if let Some(next_pos) = puzzle.move_in_direction(pos, (-1, 0)) {
                    process_beam(puzzle, state, next_pos, (-1, 0))
                }
            }
            _ => unreachable!(),
        }
    }
}

fn solve(puzzle: &Matrix<char>, start_pos: (usize, usize), start_dir: (isize, isize)) -> usize {
    let mut state = Matrix::new(puzzle.rows, puzzle.columns, (false, false, false, false));

    process_beam(puzzle, &mut state, start_pos, start_dir);

    state
        .items()
        .filter(|(_, s)| s.0 || s.1 || s.2 || s.3)
        .count()
}

fn part1(puzzle: &Matrix<char>) -> usize {
    solve(puzzle, (0, 0), (0, 1))
}

fn part2(puzzle: &Matrix<char>) -> usize {
    let mut tries: Vec<((usize, usize), (isize, isize))> = Vec::new();

    for r in 0..puzzle.rows {
        tries.push(((r, 0), (0, 1)));
        tries.push(((r, puzzle.columns - 1), (0, -1)));
    }
    for c in 0..puzzle.columns {
        tries.push(((0, c), (1, 0)));
        tries.push(((puzzle.rows - 1, c), (-1, 0)));
    }

    tries
        .iter()
        .map(|(pos, dir)| solve(puzzle, *pos, *dir))
        .max()
        .unwrap()
}

fn parse(input: &str) -> Matrix<char> {
    Matrix::from_rows(input.lines().map(|l| l.chars())).unwrap()
}

fn main() {
    let puzzle = parse(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
