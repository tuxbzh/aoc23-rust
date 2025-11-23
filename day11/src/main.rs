use std::{convert::Infallible, str::FromStr};

#[derive(Debug, Default)]
struct Puzzle {
    galaxies: Vec<(usize, usize)>,
    empty_lines: Vec<usize>,
    empty_cols: Vec<usize>,
}

impl FromStr for Puzzle {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let galaxies = s
            .lines()
            .enumerate()
            .flat_map(|(ln, l)| {
                l.chars()
                    .enumerate()
                    .filter_map(move |(cn, c)| (c == '#').then_some((ln, cn)))
            })
            .collect::<Vec<_>>();

        let max = galaxies.iter().fold((0, 0), |(maxl, maxc), (l, c)| {
            (std::cmp::max(maxl, *l), std::cmp::max(maxc, *c))
        });

        let empty_lines = (0..max.0)
            .filter(|l| galaxies.iter().all(|(ln, _)| *l != *ln))
            .collect::<Vec<_>>();
        let empty_cols = (0..max.1)
            .filter(|c| galaxies.iter().all(|(_, cn)| *c != *cn))
            .collect::<Vec<_>>();

        Ok(Puzzle {
            galaxies,
            empty_lines,
            empty_cols,
        })
    }
}

impl Puzzle {
    fn distance(&self, from: (usize, usize), to: (usize, usize), expansion: usize) -> usize {
        (std::cmp::min(from.0, to.0)..std::cmp::max(from.0, to.0))
            .map(|l| {
                if self.empty_lines.contains(&l) {
                    expansion
                } else {
                    1
                }
            })
            .sum::<usize>()
            + (std::cmp::min(from.1, to.1)..std::cmp::max(from.1, to.1))
                .map(|c| {
                    if self.empty_cols.contains(&c) {
                        expansion
                    } else {
                        1
                    }
                })
                .sum::<usize>()
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    puzzle
        .galaxies
        .iter()
        .map(|from| {
            puzzle
                .galaxies
                .iter()
                .map(|to| puzzle.distance(*from, *to, 2))
                .sum::<usize>()
        })
        .sum::<usize>()
        / 2
}

fn part2(puzzle: &Puzzle) -> usize {
    puzzle
        .galaxies
        .iter()
        .map(|from| {
            puzzle
                .galaxies
                .iter()
                .map(|to| puzzle.distance(*from, *to, 1000000))
                .sum::<usize>()
        })
        .sum::<usize>()
        / 2
}

fn main() {
    let puzzle = include_str!("../input").parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
