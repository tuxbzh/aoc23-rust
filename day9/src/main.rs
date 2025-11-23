fn predict_value(history: &[i32], part2: bool) -> i32 {
    let mut diffs = Vec::new();
    diffs.push(history.to_vec());

    loop {
        let next_diff = diffs
            .last()
            .unwrap()
            .windows(2)
            .map(|w| w[1] - w[0])
            .collect::<Vec<_>>();
        if next_diff.iter().all(|d| *d == 0) {
            break;
        }
        diffs.push(next_diff);
    }

    let mut diff = 0;

    while let Some(l) = diffs.pop() {
        if part2 {
            diff = *l.first().unwrap() - diff;
        } else {
            diff += *l.last().unwrap();
        }
    }

    diff
}

#[test]
fn test_predict() {
    let h = vec![10, 13, 16, 21, 30, 45];
    assert_eq!(predict_value(&h, false), 68);
    assert_eq!(predict_value(&h, true), 5);
}

fn part1(puzzle: &[Vec<i32>]) -> i32 {
    puzzle.iter().map(|p| predict_value(p, false)).sum()
}

fn part2(puzzle: &[Vec<i32>]) -> i32 {
    puzzle.iter().map(|p| predict_value(p, true)).sum()
}

fn main() {
    let puzzle = include_str!("../input")
        .lines()
        .map(|l| {
            l.split_whitespace()
                .map(|c| c.parse::<i32>().unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
