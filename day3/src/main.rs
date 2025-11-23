#[derive(Debug, Clone)]
struct Puzzle(Vec<Vec<(char, bool)>>);

fn parse_input(input: &str) -> Puzzle {
    Puzzle(
        input
            .lines()
            .map(|l| l.chars().map(|c| (c, false)).collect())
            .collect(),
    )
}

fn is_digit(puzzle: &Puzzle, l: isize, c: isize) -> bool {
    (l >= 0)
        && (c >= 0)
        && (l < puzzle.0.len() as isize)
        && (c < puzzle.0[l as usize].len() as isize)
        && puzzle.0[l as usize][c as usize].0.is_ascii_digit()
}

fn number_value(puzzle: &Puzzle, l: isize, mut c: isize) -> u32 {
    while is_digit(puzzle, l, c - 1) {
        c -= 1;
    }

    let mut res = 0;

    while is_digit(puzzle, l, c) {
        res = res * 10 + puzzle.0[l as usize][c as usize].0.to_digit(10).unwrap();
        c += 1;
    }

    res
}

fn mark_digit(puzzle: &mut Puzzle, l: isize, c: isize) {
    if (!is_digit(puzzle, l, c)) || puzzle.0[l as usize][c as usize].1 {
        return;
    }
    puzzle.0[l as usize][c as usize].1 = true;
    mark_digit(puzzle, l, c - 1);
    mark_digit(puzzle, l, c + 1);
}

fn mark_symbols(puzzle: &mut Puzzle) {
    for l in 0..(puzzle.0.len() as isize) {
        for c in 0..(puzzle.0[l as usize].len() as isize) {
            if (puzzle.0[l as usize][c as usize].0 == '.')
                || (puzzle.0[l as usize][c as usize].0.is_ascii_digit())
            {
                continue;
            }
            mark_digit(puzzle, l - 1, c - 1);
            mark_digit(puzzle, l, c - 1);
            mark_digit(puzzle, l + 1, c - 1);
            mark_digit(puzzle, l - 1, c);
            mark_digit(puzzle, l + 1, c);
            mark_digit(puzzle, l - 1, c + 1);
            mark_digit(puzzle, l, c + 1);
            mark_digit(puzzle, l + 1, c + 1);
        }
    }
}

fn part2(puzzle: &Puzzle) -> u32 {
    let mut res = 0;

    for l in 0..(puzzle.0.len() as isize) {
        for c in 0..(puzzle.0[l as usize].len() as isize) {
            if puzzle.0[l as usize][c as usize].0 != '*' {
                continue;
            }

            let mut product = 1;
            let mut top = 0;
            let mut total = 0;

            if is_digit(puzzle, l - 1, c - 1) {
                top += 1;
                total += 1;
                product *= number_value(puzzle, l - 1, c - 1)
            }
            if is_digit(puzzle, l - 1, c) {
                top += 1;
                if top == 1 {
                    total += 1;
                    product *= number_value(puzzle, l - 1, c)
                }
            }
            if is_digit(puzzle, l - 1, c + 1) {
                top += 1;
                if top == 1 {
                    total += 1;
                    product *= number_value(puzzle, l - 1, c + 1)
                }
                if (top == 2) && !is_digit(puzzle, l - 1, c) {
                    total += 1;
                    product *= number_value(puzzle, l - 1, c + 1)
                }
            }

            if is_digit(puzzle, l, c - 1) {
                total += 1;
                product *= number_value(puzzle, l, c - 1)
            }
            if is_digit(puzzle, l, c + 1) {
                total += 1;
                product *= number_value(puzzle, l, c + 1)
            }

            top = 0;
            if is_digit(puzzle, l + 1, c - 1) {
                top += 1;
                total += 1;
                product *= number_value(puzzle, l + 1, c - 1)
            }
            if is_digit(puzzle, l + 1, c) {
                top += 1;
                if top == 1 {
                    total += 1;
                    product *= number_value(puzzle, l + 1, c)
                }
            }
            if is_digit(puzzle, l + 1, c + 1) {
                top += 1;
                if top == 1 {
                    total += 1;
                    product *= number_value(puzzle, l + 1, c + 1)
                }
                if (top == 2) && !is_digit(puzzle, l + 1, c) {
                    total += 1;
                    product *= number_value(puzzle, l + 1, c + 1)
                }
            }

            if total == 2 {
                res += product;
            }
        }
    }

    res
}

fn part1(puzzle: &Puzzle) -> u32 {
    let mut puzzle = puzzle.clone();

    mark_symbols(&mut puzzle);

    let mut res = 0;
    let mut tmp;
    let mut l = 0;

    while l < puzzle.0.len() {
        let mut c = 0;
        tmp = 0;
        while c < puzzle.0[l].len() {
            if puzzle.0[l][c].0.is_ascii_digit() && puzzle.0[l][c].1 {
                tmp = tmp * 10 + puzzle.0[l][c].0.to_digit(10).unwrap();
            } else {
                res += tmp;
                tmp = 0;
            }
            c += 1;
        }
        res += tmp;
        l += 1;
    }

    res
}

fn main() {
    let puzzle = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
