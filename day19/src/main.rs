use std::{collections::HashMap, convert::Infallible, str::FromStr};

#[derive(Debug, Default)]
struct Puzzle {
    rules: HashMap<String, String>,
    parts: Vec<HashMap<char, u64>>,
}

impl FromStr for Puzzle {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut sp = s.split("\n\n");
        let rules = sp
            .next()
            .unwrap()
            .lines()
            .map(|l| {
                let mut ssp = l.split('{');
                let rule_name = ssp.next().unwrap().to_owned();
                let mut rule = ssp.next().unwrap().to_owned();
                rule.pop();
                (rule_name, rule)
            })
            .collect::<HashMap<_, _>>();
        let parts = sp
            .next()
            .unwrap()
            .lines()
            .map(|l| {
                let p = &l[1..(l.len() - 1)];
                let sp = p.split(',');
                sp.map(|r| {
                    let ssp = r.split_once('=').unwrap();
                    let c = ssp.0.chars().nth(0).unwrap();
                    let n = ssp.1.parse::<u64>().unwrap();
                    (c, n)
                })
                .collect::<HashMap<_, _>>()
            })
            .collect::<Vec<_>>();
        Ok(Puzzle { rules, parts })
    }
}

impl Puzzle {
    fn process_rule(&self, rule_name: &str, part: &HashMap<char, u64>) -> bool {
        if rule_name == "A" {
            return true;
        }
        if rule_name == "R" {
            return false;
        }

        let rule = self.rules.get(rule_name).unwrap();
        let sp = rule.split(',');
        for rule_part in sp {
            if rule_part.contains('>') {
                let mut ssp = rule_part.split('>');
                let c = ssp.next().unwrap().chars().nth(0).unwrap();
                let (vals, next) = ssp.next().unwrap().split_once(':').unwrap();
                let val = vals.parse::<u64>().unwrap();
                if *part.get(&c).unwrap() > val {
                    return self.process_rule(next, part);
                }
            } else if rule_part.contains('<') {
                let mut ssp = rule_part.split('<');
                let c = ssp.next().unwrap().chars().nth(0).unwrap();
                let (vals, next) = ssp.next().unwrap().split_once(':').unwrap();
                let val = vals.parse::<u64>().unwrap();
                if *part.get(&c).unwrap() < val {
                    return self.process_rule(next, part);
                }
            } else {
                return self.process_rule(rule_part, part);
            }
        }
        unreachable!()
    }

    fn process_rule_interval(
        &self,
        rule_name: &str,
        mut start_interval: HashMap<char, (u64, u64)>,
        valid_intervals: &mut Vec<HashMap<char, (u64, u64)>>,
    ) {
        if rule_name == "A" {
            valid_intervals.push(start_interval);
            return;
        }
        if rule_name == "R" {
            return;
        }

        let rule = self.rules.get(rule_name).unwrap();
        let sp = rule.split(',');
        for rule_part in sp {
            if rule_part.contains('>') {
                let mut ssp = rule_part.split('>');
                let c = ssp.next().unwrap().chars().nth(0).unwrap();
                let (vals, next_rule) = ssp.next().unwrap().split_once(':').unwrap();
                let val = vals.parse::<u64>().unwrap();

                let &(start_interval_start, start_interval_end) = start_interval.get(&c).unwrap();

                if start_interval_end <= val {
                    continue;
                }
                if start_interval_start > val {
                    return self.process_rule_interval(rule_part, start_interval, valid_intervals);
                }

                let mut new_interval_1 = start_interval.clone();
                new_interval_1.get_mut(&c).unwrap().1 = val;
                let mut new_interval_2 = start_interval.clone();
                new_interval_2.get_mut(&c).unwrap().0 = val + 1;

                self.process_rule_interval(next_rule, new_interval_2, valid_intervals);
                start_interval = new_interval_1;
            } else if rule_part.contains('<') {
                let mut ssp = rule_part.split('<');
                let c = ssp.next().unwrap().chars().nth(0).unwrap();
                let (vals, next_rule) = ssp.next().unwrap().split_once(':').unwrap();
                let val = vals.parse::<u64>().unwrap();

                let &(start_interval_start, start_interval_end) = start_interval.get(&c).unwrap();

                if start_interval_end < val {
                    return self.process_rule_interval(rule_part, start_interval, valid_intervals);
                }
                if start_interval_start >= val {
                    continue;
                }

                let mut new_interval_1 = start_interval.clone();
                new_interval_1.get_mut(&c).unwrap().1 = val - 1;
                let mut new_interval_2 = start_interval.clone();
                new_interval_2.get_mut(&c).unwrap().0 = val;

                self.process_rule_interval(next_rule, new_interval_1, valid_intervals);
                start_interval = new_interval_2;
            } else {
                return self.process_rule_interval(rule_part, start_interval, valid_intervals);
            }
        }
        unreachable!()
    }
}

fn part_val(part: &HashMap<char, u64>) -> u64 {
    part.values().sum()
}

fn part1(puzzle: &Puzzle) -> u64 {
    puzzle
        .parts
        .iter()
        .filter(|&p| puzzle.process_rule("in", p))
        .map(part_val)
        .sum()
}

fn part2(puzzle: &Puzzle) -> u64 {
    let mut valid_intervals = Vec::new();
    let mut start_interval = HashMap::new();
    start_interval.insert('x', (1, 4000));
    start_interval.insert('m', (1, 4000));
    start_interval.insert('a', (1, 4000));
    start_interval.insert('s', (1, 4000));
    puzzle.process_rule_interval("in", start_interval, &mut valid_intervals);
    valid_intervals
        .iter()
        .map(|i| i.values().map(|&(s, e)| e - s + 1).product::<u64>())
        .sum()
}

#[test]
fn test_parts() {
    let puzzle: Puzzle = include_str!("../input_test").parse().unwrap();
    assert_eq!(part1(&puzzle), 19114);
    assert_eq!(part2(&puzzle), 167409079868000);
}

fn main() {
    let puzzle: Puzzle = include_str!("../input").parse().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
