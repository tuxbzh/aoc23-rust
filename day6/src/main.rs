use std::{convert::Infallible, str::FromStr};

#[derive(Default, Clone, Copy, Debug)]
struct Race(u64, u64);

impl Race {
    fn solve(&self) -> u64 {
        // Trying to solve (self.0 - x) * x = self.1
        // - x^2 + self.0 * x - self.1 = 0

        let a = -1f64;
        let b = self.0 as f64;
        let c = -(self.1 as f64);

        let delta = b * b - 4f64 * a * c;
        let z0 = (-b - delta.sqrt()) / (2f64 * a);
        let z1 = (-b + delta.sqrt()) / (2f64 * a);

        (z0.floor() - z1.ceil()) as u64 + 1

        /*
        let first = (1..self.0)
            .find(|load_time| ((self.0 - load_time) * load_time) > self.1)
            .unwrap();
        let last = (1..self.0)
            .rev()
            .find(|load_time| ((self.0 - load_time) * load_time) > self.1)
            .unwrap();
        last - first + 1 */
    }
}

#[derive(Default, Debug)]
struct Races(Vec<Race>);

impl FromStr for Races {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut l = s.lines();
        let times = l
            .next()
            .unwrap()
            .split_whitespace()
            .skip(1)
            .map(|i| i.parse::<u64>().unwrap())
            .collect::<Vec<_>>();
        let distances = l
            .next()
            .unwrap()
            .split_whitespace()
            .skip(1)
            .map(|i| i.parse::<u64>().unwrap())
            .collect::<Vec<_>>();
        Ok(Self(
            times
                .into_iter()
                .zip(distances)
                .map(|(t, d)| Race(t, d))
                .collect(),
        ))
    }
}

fn part1(races: &Races) -> u64 {
    races.0.iter().map(|r| r.solve()).product()
}

fn part2(input: &str) -> u64 {
    let mut l = input.lines();
    let time = l
        .next()
        .unwrap()
        .split(':')
        .nth(1)
        .unwrap()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .parse::<u64>()
        .unwrap();
    let distance = l
        .next()
        .unwrap()
        .split(':')
        .nth(1)
        .unwrap()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .parse::<u64>()
        .unwrap();
    Race(time, distance).solve()
}

fn main() {
    let races = include_str!("../input").parse::<Races>().unwrap();
    println!("Part 1 = {}", part1(&races));
    println!("Part 2 = {}", part2(include_str!("../input")));
}
