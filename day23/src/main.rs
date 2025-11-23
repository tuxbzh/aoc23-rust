use std::collections::HashSet;

use pathfinding::{
    kuhn_munkres::Weights,
    matrix::{directions::DIRECTIONS_4, Matrix},
};

fn parse(input: &str) -> Matrix<char> {
    Matrix::from_rows(input.lines().map(|l| l.chars())).unwrap()
}

fn visit(
    puzzle: &Matrix<char>,
    pos: (usize, usize),
    end: (usize, usize),
    visited: HashSet<(usize, usize)>,
    len: u32,
) -> Option<u32> {
    if pos == end {
        return Some(len);
    }

    DIRECTIONS_4
        .iter()
        .filter(|&&(dir_r, dir_c)| {
            (puzzle[pos] == '.')
                || ((puzzle[pos] == '^') && (dir_r == -1))
                || ((puzzle[pos] == 'v') && (dir_r == 1))
                || ((puzzle[pos] == '<') && (dir_c == -1))
                || ((puzzle[pos] == '>') && (dir_c == 1))
        })
        .filter_map(|&dir| puzzle.move_in_direction(pos, dir))
        .filter(|&next_pos| puzzle[next_pos] != '#')
        .filter(|next_pos| !visited.contains(next_pos))
        .filter_map(|next_pos| {
            let mut next_visited = visited.clone();
            next_visited.insert(next_pos);
            visit(puzzle, next_pos, end, next_visited, len + 1)
        })
        .max()
}

fn part1(puzzle: &Matrix<char>) -> u32 {
    let start = (
        0,
        (0..puzzle.columns())
            .find(|&c| puzzle[(0, c)] == '.')
            .unwrap(),
    );
    let end = (
        puzzle.rows() - 1,
        (0..puzzle.columns())
            .find(|&c| puzzle[(puzzle.rows() - 1, c)] == '.')
            .unwrap(),
    );
    let mut visited = HashSet::new();
    visited.insert(start);
    visit(puzzle, start, end, visited, 0).unwrap()
}

fn visit2(
    puzzle: &Matrix<char>,
    pos: (usize, usize),
    end: (usize, usize),
    visited: &mut Matrix<bool>,
    len: u32,
    max_len: &mut u32,
) {
    visited[pos] = true;

    if pos == end {
        println!("{}", *max_len);
        if len > *max_len {
            *max_len = len;
        }
        visited[pos] = false;
        return;
    }

    let next_pos = DIRECTIONS_4
        .iter()
        .filter_map(|&dir| puzzle.move_in_direction(pos, dir))
        .filter(|&next_pos| puzzle[next_pos] != '#')
        .filter(|next_pos| !visited[*next_pos])
        .collect::<Vec<_>>();

    for np in next_pos {
        visit2(puzzle, np, end, visited, len + 1, max_len);
    }

    visited[pos] = false;
}

fn part2(puzzle: &Matrix<char>) -> u32 {
    let start = (
        0,
        (0..puzzle.columns())
            .find(|&c| puzzle[(0, c)] == '.')
            .unwrap(),
    );
    let end = (
        puzzle.rows() - 1,
        (0..puzzle.columns())
            .find(|&c| puzzle[(puzzle.rows() - 1, c)] == '.')
            .unwrap(),
    );

    let mut visited = Matrix::new(puzzle.rows, puzzle.columns, false);
    let mut max_len = 0;

    visited[start] = true;

    visit2(puzzle, start, end, &mut visited, 0, &mut max_len);

    max_len
}

fn main() {
    let puzzle = parse(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
