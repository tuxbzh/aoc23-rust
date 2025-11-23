use std::cmp::{max, min};
use std::collections::{HashMap, HashSet};

fn solve(
    puzzle: &[((u32, u32, u32), (u32, u32, u32))],
    except_brick: Option<usize>,
) -> (usize, Vec<u32>) {
    let mut ground: HashMap<(u32, u32), (u32, usize)> = HashMap::new(); // K = (x, y), V = (height, brick_idx)
    let mut support: Vec<Vec<usize>> = Vec::new(); // Idx = brick_idx, val = list of brick_idx on which
                                                   // the brick rests on
    let mut brick_h = Vec::new();

    for brick_idx in 0..puzzle.len() {
        if let Some(x) = except_brick {
            if x == brick_idx {
                support.push(Vec::new());
                brick_h.push(0);
                continue;
            }
        }

        let ((x1, y1, z1), (x2, y2, z2)) = puzzle[brick_idx];

        // Find the highest ground
        let mut h = 0;
        let mut supporting: Vec<usize> = Vec::new();

        for x in min(x1, x2)..(max(x1, x2) + 1) {
            for y in min(y1, y2)..(max(y1, y2) + 1) {
                let (hxy, bxy) = ground.entry((x, y)).or_insert((0, 0));
                if *hxy > h {
                    h = *hxy;
                    supporting = vec![*bxy];
                } else if (*hxy == h) && (*hxy != 0) && !supporting.contains(bxy) {
                    supporting.push(*bxy);
                }
            }
        }

        support.push(supporting);
        brick_h.push(h);

        // Update the ground
        for x in min(x1, x2)..(max(x1, x2) + 1) {
            for y in min(y1, y2)..(max(y1, y2) + 1) {
                let (hxy, bxy) = ground.get_mut(&(x, y)).unwrap();
                *hxy = h + max(z1, z2) - min(z1, z2) + 1;
                *bxy = brick_idx;
            }
        }
    }

    let mut res = (0..puzzle.len()).collect::<HashSet<_>>();

    for brick_idx in 0..puzzle.len() {
        let supporting = &support[brick_idx];
        if supporting.len() == 1 {
            res.remove(&supporting[0]);
        }
    }

    (res.len(), brick_h)
}

fn part1(puzzle: &[((u32, u32, u32), (u32, u32, u32))]) -> usize {
    solve(puzzle, None).0
}

fn part2(puzzle: &[((u32, u32, u32), (u32, u32, u32))]) -> usize {
    let (_, normal_h) = solve(puzzle, None);
    let mut res = 0;

    for brick_idx in 0..puzzle.len() {
        let (_, h_wo_brick) = solve(puzzle, Some(brick_idx));
        for i in 0..puzzle.len() {
            if i == brick_idx {
                continue;
            }
            if h_wo_brick[i] < normal_h[i] {
                res += 1;
            }
        }
    }

    res
}

#[test]
fn test_parts() {
    let input =
        "1,0,1~1,2,1\n0,0,2~2,0,2\n0,2,3~2,2,3\n0,0,4~0,2,4\n2,0,5~2,2,5\n0,1,6~2,1,6\n1,1,8~1,1,9";
    let puzzle = parse(input);
    assert_eq!(part1(&puzzle), 5);
    assert_eq!(part2(&puzzle), 7);
}

fn parse(input: &str) -> Vec<((u32, u32, u32), (u32, u32, u32))> {
    let mut res = input
        .lines()
        .map(|l| {
            let mut sp = l.split(&[',', '~'][..]);
            let x1 = sp.next().unwrap().parse::<u32>().unwrap();
            let y1 = sp.next().unwrap().parse::<u32>().unwrap();
            let z1 = sp.next().unwrap().parse::<u32>().unwrap();
            let x2 = sp.next().unwrap().parse::<u32>().unwrap();
            let y2 = sp.next().unwrap().parse::<u32>().unwrap();
            let z2 = sp.next().unwrap().parse::<u32>().unwrap();
            ((x1, y1, z1), (x2, y2, z2))
        })
        .collect::<Vec<_>>();

    res.sort_unstable_by_key(|&((_, _, z1), (_, _, z2))| min(z1, z2));

    res
}

fn main() {
    let puzzle = parse(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
