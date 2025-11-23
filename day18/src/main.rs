fn compute_area(puzzle: &[(char, i64)]) -> i64 {
    let (mut pos_l, mut pos_c) = (0i64, 0i64);
    let mut area = 0;
    let mut perim = 0;

    for (c, n) in puzzle {
        let (previous_l, previous_c) = (pos_l, pos_c);
        match *c {
            'U' => pos_l -= *n,
            'D' => pos_l += *n,
            'L' => pos_c -= *n,
            'R' => pos_c += *n,
            _ => unreachable!(),
        }
        area += (previous_l + pos_l) * (previous_c - pos_c);
        perim += n;
    }

    area.abs() / 2 + perim / 2 + 1
}

fn part1(input: &str) -> i64 {
    let puzzle = parse_part1(input);
    compute_area(&puzzle)
}

fn part2(input: &str) -> i64 {
    let puzzle = parse_part2(input);
    compute_area(&puzzle)
}

#[test]
fn test() {
    let input = "R 6 (#70c710)\nD 5 (#0dc571)\nL 2 (#5713f0)\nD 2 (#d2c081)\nR 2 (#59c680)\nD 2 (#411b91)\nL 5 (#8ceee2)\nU 2 (#caa173)\nL 1 (#1b58a2)\nU 2 (#caa171)\nR 2 (#7807d2)\nU 3 (#a77fa3)\nL 2 (#015232)\nU 2 (#7a21e3)";
    assert_eq!(part1(input), 62);
    assert_eq!(part2(input), 952408144115);
}

fn parse_part1(input: &str) -> Vec<(char, i64)> {
    input
        .lines()
        .map(|l| {
            let mut sp = l.split_whitespace();
            let c = sp.next().unwrap().chars().next().unwrap();
            let n = sp.next().unwrap().parse::<i64>().unwrap();
            (c, n)
        })
        .collect()
}

fn parse_part2(input: &str) -> Vec<(char, i64)> {
    input
        .lines()
        .map(|l| {
            let mut sp = l.split('#');
            let st = sp.nth(1).unwrap();
            let n = i64::from_str_radix(&st[0..5], 16).unwrap();
            let c = match st.chars().nth(5).unwrap() {
                '0' => 'R',
                '1' => 'D',
                '2' => 'L',
                '3' => 'U',
                _ => unreachable!(),
            };
            (c, n)
        })
        .collect()
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", part1(input));
    println!("Part 2 = {}", part2(input));
}
