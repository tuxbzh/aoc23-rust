use std::{cmp::min, convert::Infallible, str::FromStr};

#[derive(Debug, Clone, Copy, Default)]
struct Range {
    dst_start: u64,
    src_start: u64,
    len: u64,
}

impl Range {
    fn is_in_range(&self, src: u64) -> bool {
        (src >= self.src_start) && (src < self.src_start + self.len)
    }

    fn convert(&self, src: u64) -> Option<u64> {
        self.is_in_range(src)
            .then(|| self.dst_start + (src - self.src_start))
    }

    fn last_src(&self) -> u64 {
        self.src_start + self.len - 1
    }
}

impl FromStr for Range {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        //dbg!(s);
        let mut res: Self = Default::default();
        let mut r = s.split_whitespace();
        res.dst_start = r.next().unwrap().parse().unwrap();
        res.src_start = r.next().unwrap().parse().unwrap();
        res.len = r.next().unwrap().parse().unwrap();
        Ok(res)
    }
}

#[derive(Debug, Default)]
struct Map(Vec<Range>);

impl Map {
    fn convert(&self, src: u64) -> u64 {
        self.0.iter().find_map(|r| r.convert(src)).unwrap_or(src)
    }

    fn convert_interval(&self, src_int: (u64, u64)) -> Vec<(u64, u64)> {
        let mut res = Vec::new();

        let mut s = src_int.0;

        while s < src_int.0 + src_int.1 {
            let r = self.0.iter().find(|r| r.is_in_range(s));
            if let Some(r) = r {
                let last_s = min(r.last_src(), src_int.0 + src_int.1 - 1);
                res.push((r.convert(s).unwrap(), last_s - s + 1));
                s = last_s + 1;
            } else {
                let next_range_s = self
                    .0
                    .iter()
                    .filter_map(|range| (range.src_start > s).then_some(range.src_start))
                    .min();
                if let Some(next_s) = next_range_s {
                    if next_s < src_int.0 + src_int.1 {
                        res.push((s, next_s - s));
                        s = next_s;
                    } else {
                        res.push((s, src_int.0 + src_int.1 - s));
                        break;
                    }
                } else {
                    res.push((s, src_int.0 + src_int.1 - s));
                    break;
                }
            }
        }

        res
    }
}

#[test]
fn test_int() {
    let mut m: Map = Default::default();
    m.0.push(Range {
        src_start: 3,
        dst_start: 103,
        len: 1,
    });
    m.0.push(Range {
        src_start: 5,
        dst_start: 105,
        len: 3,
    });
    m.0.push(Range {
        src_start: 9,
        dst_start: 109,
        len: 10,
    });
    assert_eq!(
        m.convert_interval((1, 10)),
        [(1, 2), (103, 1), (4, 1), (105, 3), (8, 1), (109, 2)]
    );
}

#[derive(Debug, Default)]
struct Puzzle {
    seeds: Vec<u64>,
    maps: Vec<Map>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut res: Self = Default::default();
        let mut lines = s.lines();

        // Seeds
        let sp = lines.next().unwrap().split_whitespace().skip(1);
        res.seeds = sp.map(|sub| sub.parse::<u64>().unwrap()).collect();
        lines.next();
        lines.next();

        // Maps
        let mut map: Map = Default::default();
        while let Some(l) = lines.next() {
            if l.is_empty() {
                res.maps.push(map);
                map = Default::default();
                lines.next();
                continue;
            }
            map.0.push(l.parse().unwrap());
        }
        res.maps.push(map);

        Ok(res)
    }
}

impl Puzzle {
    fn convert(&self, src: u64) -> u64 {
        self.maps.iter().fold(src, |i, m| m.convert(i))
    }

    fn convert_interval(&self, src: (u64, u64)) -> Vec<(u64, u64)> {
        self.maps.iter().fold(vec![src], |i, m| {
            i.iter().flat_map(|ii| m.convert_interval(*ii)).collect()
        })
    }
}

fn part1(puzzle: &Puzzle) -> u64 {
    puzzle
        .seeds
        .iter()
        .map(|s| puzzle.convert(*s))
        .min()
        .unwrap()
}

fn part2(puzzle: &Puzzle) -> u64 {
    let mut seeds_i = puzzle.seeds.iter();
    let mut res = None;
    while let Some(s) = seeds_i.next() {
        let int = (*s, *seeds_i.next().unwrap());
        let m = *puzzle
            .convert_interval(int)
            .iter()
            .map(|(st, _)| st)
            .min()
            .unwrap();
        if res.is_none() {
            res = Some(m);
        } else {
            res = Some(min(m, res.unwrap()));
        }
    }
    res.unwrap()
}

fn main() {
    let input = include_str!("../input");
    let puzzle: Puzzle = input.parse().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
