use std::{collections::HashMap, usize};

use pathfinding::matrix::Matrix;

fn parse(s: &str) -> Matrix<char> {
    Matrix::from_rows(s.lines().map(|l| l.chars())).unwrap()
}

fn move_north(puzzle: &mut Matrix<char>) {
    for col in 0..puzzle.columns {
        let mut first_free = None;
        for row in 0..puzzle.rows {
            if puzzle[(row, col)] == '.' && first_free.is_none() {
                first_free = Some(row);
            }
            if puzzle[(row, col)] == '#' {
                first_free = None;
            }
            if puzzle[(row, col)] == 'O' && first_free.is_some() {
                puzzle.swap((row, col), (first_free.unwrap(), col));
                first_free = Some(first_free.unwrap() + 1);
            }
        }
    }
}

fn compute_load(puzzle: &Matrix<char>) -> usize {
    puzzle
        .iter()
        .enumerate()
        .map(|(ln, l)| {
            l.iter()
                .filter_map(|c| (*c == 'O').then_some(puzzle.rows - ln))
                .sum::<usize>()
        })
        .sum()
}

fn cycle(puzzle: &mut Matrix<char>) {
    for _ in 0..4 {
        move_north(puzzle);
        puzzle.rotate_cw(1);
    }
}

fn part1(puzzle: &mut Matrix<char>) -> usize {
    move_north(puzzle);
    compute_load(puzzle)
}

fn part2(puzzle: &mut Matrix<char>) -> usize {
    let mut hm = HashMap::new();
    let mut cycle_num = 0;
    let cycle_len;
    let start_cycle;
    let mut p = puzzle.clone();
    loop {
        cycle(&mut p);
        cycle_num += 1;
        if let Some(old_cycle_num) = hm.insert(p.clone(), cycle_num) {
            cycle_len = cycle_num - old_cycle_num;
            start_cycle = old_cycle_num;
            break;
        }
    }

    let num_cycles = (1_000_000_000 - start_cycle) % cycle_len + start_cycle;

    for _ in 0..num_cycles {
        cycle(puzzle);
    }

    compute_load(puzzle)
}

fn main() {
    let mut puzzle = parse(include_str!("../input"));
    println!("Part 1 = {}", part1(&mut puzzle.clone()));
    println!("Part 2 = {}", part2(&mut puzzle));
}
