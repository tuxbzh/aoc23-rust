fn parse_line(line: &str) -> u32 {
    let (f, l) = line
        .chars()
        .fold((None, None), |(f, l), c| match (c.to_digit(10), f) {
            (Some(d), None) => (Some(d), Some(d)),
            (Some(d), _) => (f, Some(d)),
            _ => (f, l),
        });

    f.unwrap() * 10 + l.unwrap()
}

fn part1(puzzle: &str) -> u32 {
    puzzle.lines().map(parse_line).sum()
}

fn part2(puzzle: &str) -> u32 {
    puzzle
        .lines()
        .map(|l| {
            let mut s = l.to_owned();
            s = s.replace("one", "o1e");
            s = s.replace("two", "t2o");
            s = s.replace("three", "t3e");
            s = s.replace("four", "f4r");
            s = s.replace("five", "f5e");
            s = s.replace("six", "s6x");
            s = s.replace("seven", "s7n");
            s = s.replace("eight", "e8t");
            s = s.replace("nine", "n9e");
            s
        })
        .map(|l| parse_line(&l))
        .sum()
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", part1(input));
    println!("Part 2 = {}", part2(input));
}
