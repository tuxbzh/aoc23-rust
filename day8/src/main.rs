use std::{collections::HashMap, convert::Infallible, str::FromStr};

#[derive(Debug, Default)]
struct Puzzle {
    instructions: String,
    nodes: HashMap<String, (String, String)>,
}

impl FromStr for Puzzle {
    type Err = Infallible;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut res: Puzzle = Default::default();
        let mut lines = s.lines();
        res.instructions = lines.next().unwrap().to_owned();

        for l in lines.skip(1) {
            let mut sp = l.split_whitespace();
            let node = sp.next().unwrap().to_owned();
            sp.next();
            let left = sp
                .next()
                .unwrap()
                .trim_start_matches('(')
                .trim_end_matches(',')
                .to_owned();
            let right = sp.next().unwrap().trim_end_matches(')').to_owned();
            res.nodes.insert(node, (left, right));
        }

        Ok(res)
    }
}

impl Puzzle {
    fn solve(&self, start_node: &str, part2: bool) -> u64 {
        let mut res = 0;
        let mut current_node = start_node;

        for i in self.instructions.chars().cycle() {
            if i == 'L' {
                current_node = &self.nodes.get(current_node).unwrap().0;
            } else {
                current_node = &self.nodes.get(current_node).unwrap().1;
            }
            res += 1;
            if current_node == "ZZZ" && !part2 {
                break;
            }
            if current_node.ends_with('Z') && part2 {
                break;
            }
        }

        res
    }
}

fn part1(puzzle: &Puzzle) -> u64 {
    puzzle.solve("AAA", false)
}

fn part2(puzzle: &Puzzle) -> u64 {
    puzzle
        .nodes
        .keys()
        .filter(|n| n.ends_with('A'))
        .map(|sn| puzzle.solve(sn, true))
        .reduce(num_integer::lcm)
        .unwrap()
}

fn main() {
    let puzzle = include_str!("../input").parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
