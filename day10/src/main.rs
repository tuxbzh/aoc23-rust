use std::{convert::Infallible, str::FromStr};

#[derive(Debug, Default)]
struct Puzzle {
    maze: Vec<Vec<char>>,
    start: (usize, usize), // line, col
    loops: Vec<(usize, usize)>,
}

impl FromStr for Puzzle {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let maze = s
            .lines()
            .map(|l| l.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let start = maze
            .iter()
            .enumerate()
            .find_map(|(line, l)| {
                l.iter()
                    .enumerate()
                    .find_map(|(col, c)| (*c == 'S').then_some(col))
                    .map(|col| (line, col))
            })
            .unwrap();
        Ok(Puzzle {
            maze,
            start,
            loops: vec![start],
        })
    }
}

impl Puzzle {
    fn next(&self, pos: (usize, usize), from: (usize, usize)) -> (usize, usize) {
        match self.maze[pos.0][pos.1] {
            '|' => {
                if from.0 == pos.0 - 1 {
                    (pos.0 + 1, pos.1)
                } else {
                    (pos.0 - 1, pos.1)
                }
            }
            '-' => {
                if from.1 == pos.1 - 1 {
                    (pos.0, pos.1 + 1)
                } else {
                    (pos.0, pos.1 - 1)
                }
            }
            'L' => {
                if from.0 == pos.0 - 1 {
                    (pos.0, pos.1 + 1)
                } else {
                    (pos.0 - 1, pos.1)
                }
            }
            'J' => {
                if from.0 == pos.0 - 1 {
                    (pos.0, pos.1 - 1)
                } else {
                    (pos.0 - 1, pos.1)
                }
            }
            '7' => {
                if from.0 == pos.0 + 1 {
                    (pos.0, pos.1 - 1)
                } else {
                    (pos.0 + 1, pos.1)
                }
            }
            'F' => {
                if from.0 == pos.0 + 1 {
                    (pos.0, pos.1 + 1)
                } else {
                    (pos.0 + 1, pos.1)
                }
            }
            _ => {
                dbg!(from);
                dbg!(pos);
                unreachable!();
            }
        }
    }
}

fn part1(puzzle: &mut Puzzle) -> u32 {
    let mut pos = puzzle.start;
    let mut from = puzzle.start;
    let mut i: u32 = 1;

    if (pos.0 > 0)
        && ((puzzle.maze[pos.0 - 1][pos.1] == '|')
            || (puzzle.maze[pos.0 - 1][pos.1] == 'F')
            || (puzzle.maze[pos.0 - 1][pos.1] == '7'))
    {
        pos = (pos.0 - 1, pos.1);
    } else if (pos.0 < puzzle.maze.len() - 1)
        && ((puzzle.maze[pos.0 + 1][pos.1] == '|')
            || (puzzle.maze[pos.0 + 1][pos.1] == 'L')
            || (puzzle.maze[pos.0 + 1][pos.1] == 'J'))
    {
        pos = (pos.0 + 1, pos.1);
    } else if (pos.1 > 0)
        && ((puzzle.maze[pos.0][pos.1 - 1] == '-')
            || (puzzle.maze[pos.0][pos.1 - 1] == 'L')
            || (puzzle.maze[pos.0][pos.1 - 1] == 'F'))
    {
        pos = (pos.0, pos.1 - 1);
    } else {
        unreachable!();
    }

    loop {
        let next = puzzle.next(pos, from);
        i += 1;
        if next == puzzle.start {
            return i / 2;
        }
        from = pos;
        pos = next;
        puzzle.loops.push(pos);
    }
}

fn part2(puzzle: &Puzzle) -> u32 {
    let mut res = 0;

    for (l_num, l) in puzzle.maze.iter().enumerate() {
        let mut num_pipe = 0;
        for (c_num, c) in l.iter().enumerate() {
            if puzzle.loops.contains(&(l_num, c_num)) {
                if (*c == '|') || (*c == 'J') || (*c == 'L') {
                    num_pipe += 1;
                }
            } else if num_pipe % 2 == 1 {
                res += 1;
            }
        }
    }

    res
}

fn main() {
    let mut puzzle = include_str!("../input").parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&mut puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
