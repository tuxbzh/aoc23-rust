use std::{cmp::max, convert::Infallible, str::FromStr};

#[derive(Debug, Clone, Copy, Default)]
struct Draw {
    r: u32,
    g: u32,
    b: u32,
}

impl FromStr for Draw {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut res: Self = Default::default();
        let mut n = 0;
        for item in s.split(&[',', ' '][..]) {
            if item.is_empty() {
                continue;
            }
            match item {
                "red" => {
                    res.r = n;
                }
                "green" => {
                    res.g = n;
                }
                "blue" => {
                    res.b = n;
                }
                _ => {
                    n = item.parse::<u32>().unwrap();
                }
            }
        }
        Ok(res)
    }
}

#[derive(Debug, Default)]
struct Game {
    draws: Vec<Draw>,
}

impl FromStr for Game {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut res: Self = Default::default();
        for item in s.split(';') {
            res.draws.push(item.parse::<Draw>().unwrap());
        }
        Ok(res)
    }
}

fn parse_input(input: &str) -> Vec<Game> {
    let mut res = Vec::new();
    for line in input.lines() {
        let mut sp = line.split(':');
        sp.next().unwrap();
        res.push(sp.next().unwrap().parse::<Game>().unwrap());
    }
    res
}

fn part1(games: &[Game]) -> usize {
    games
        .iter()
        .enumerate()
        .filter_map(|(i, g)| {
            g.draws
                .iter()
                .all(|d| (d.r <= 12) && (d.g <= 13) && (d.b <= 14))
                .then_some(i + 1)
        })
        .sum()
}

fn part2(games: &[Game]) -> u32 {
    games
        .iter()
        .map(|g| {
            let (mr, mg, mb) = g.draws.iter().fold((0, 0, 0), |(mr, mg, mb), d| {
                (max(mr, d.r), max(mg, d.g), max(mb, d.b))
            });
            mr * mg * mb
        })
        .sum()
}

fn main() {
    let input = include_str!("../input");
    let games = parse_input(input);
    println!("Part 1 = {}", part1(&games));
    println!("Part 2 = {}", part2(&games));
}
