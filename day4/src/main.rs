use std::{collections::HashSet, convert::Infallible, str::FromStr};

#[derive(Debug, Default)]
struct Card {
    win: HashSet<u32>,
    num: HashSet<u32>,
    matches: u32,
}

impl FromStr for Card {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut res: Self = Default::default();
        let mut sp = s.split(&[':', '|'][..]).skip(1);
        res.win.extend(
            sp.next()
                .unwrap()
                .split_whitespace()
                .map(|s| s.parse::<u32>().unwrap()),
        );
        res.num.extend(
            sp.next()
                .unwrap()
                .split_whitespace()
                .map(|s| s.parse::<u32>().unwrap()),
        );

        res.matches = res.win.intersection(&res.num).count() as u32;

        Ok(res)
    }
}

fn parse(input: &str) -> Vec<Card> {
    input.lines().map(|l| l.parse::<Card>().unwrap()).collect()
}

fn part1(puzzle: &[Card]) -> u32 {
    puzzle
        .iter()
        .map(|c| {
            if c.matches == 0 {
                0
            } else {
                2u32.pow(c.matches - 1)
            }
        })
        .sum()
}

fn part2(puzzle: &[Card]) -> u32 {
    let mut num_cards = Vec::new();
    num_cards.resize(puzzle.len(), 1u32);

    for i in 0..puzzle.len() {
        if puzzle[i].matches != 0 {
            for j in (i + 1)..(i + 1 + puzzle[i].matches as usize) {
                if j < num_cards.len() {
                    num_cards[j] += num_cards[i];
                }
            }
        }
    }

    num_cards.iter().sum()
}

fn main() {
    let puzzle = parse(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
