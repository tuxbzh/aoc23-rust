use std::{isize, usize};

use pathfinding::prelude::{dfs_reach, directions::DIRECTIONS_4, Matrix};

#[derive(Debug)]
struct Puzzle {
    garden: Matrix<char>,
    start: (usize, usize),
}

fn parse(input: &str) -> Puzzle {
    let garden = Matrix::from_rows(input.lines().map(|l| l.chars())).unwrap();
    let start = garden
        .items()
        .find_map(|(pos, c)| (*c == 'S').then_some(pos))
        .unwrap();
    Puzzle { garden, start }
}

fn solve(puzzle: &Puzzle, steps: i32) -> usize {
    dfs_reach(
        ((puzzle.start.0 as isize, puzzle.start.1 as isize), 0),
        |&((pos_r, pos_c), s)| {
            DIRECTIONS_4.iter().filter_map(move |&(dir_r, dir_c)| {
                let coord_r = pos_r + dir_r;
                let coord_c = pos_c + dir_c;
                let garden_coord_r = coord_r.rem_euclid(puzzle.garden.rows as isize) as usize;
                let garden_coord_c = coord_c.rem_euclid(puzzle.garden.rows as isize) as usize;
                if (puzzle.garden[(garden_coord_r, garden_coord_c)] == '#') || (s == steps) {
                    return None;
                }
                Some(((coord_r, coord_c), s + 1))
            })
        },
    )
    .filter(|&(_, s)| s == steps)
    .count()
}

fn part1(puzzle: &Puzzle) -> usize {
    solve(puzzle, 64)
}

fn part2(puzzle: &Puzzle) -> usize {
    let s1 = solve(puzzle, 65);
    println!("#65 -> {s1}");
    let s2 = solve(puzzle, 196);
    println!("#196 -> {s2}");
    let s3 = solve(puzzle, 327);
    println!("#327 -> {s3}");

    let c = s1;
    let b = (4 * s2 - 3 * s1 - s3) / 2;
    let a = s2 - b - c;

    let x = (26501365 - 65) / 131;

    a * x * x + b * x + c
}

fn main() {
    let puzzle = parse(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
