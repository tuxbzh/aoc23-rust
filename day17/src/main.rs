use pathfinding::{directed::dijkstra::dijkstra, kuhn_munkres::Weights, matrix::Matrix};

fn parse(input: &str) -> Matrix<u32> {
    Matrix::from_rows(
        input
            .lines()
            .map(|l| l.chars().map(|c| c.to_digit(10).unwrap())),
    )
    .unwrap()
}

fn solve(puzzle: &Matrix<u32>, min_before_turn: u32, max_before_turn: u32) -> u32 {
    let (_, res) = dijkstra(
        &((0, 0), (0, 0), 0),
        |&((l, c), (dir_l, dir_c), nv)| {
            let next_dir = vec![(-1, 0), (1, 0), (0, -1), (0, 1)];
            let mut succ = Vec::new();
            for (nd_l, nd_c) in next_dir {
                if (nd_l == -dir_l) && (nd_c == -dir_c) {
                    continue;
                }
                if let Some((n_l, n_c)) = puzzle.move_in_direction((l, c), (nd_l, nd_c)) {
                    if (nd_l == dir_l) && (nd_c == dir_c) {
                        if nv < max_before_turn {
                            succ.push((((n_l, n_c), (nd_l, nd_c), nv + 1), puzzle[(n_l, n_c)]));
                        }
                    } else if (nv >= min_before_turn) || (nv == 0) {
                        succ.push((((n_l, n_c), (nd_l, nd_c), 1), puzzle[(n_l, n_c)]));
                    }
                }
            }
            succ
        },
        |&((l, c), _, nv)| {
            (l == puzzle.rows - 1) && (c == puzzle.columns() - 1) && (nv >= min_before_turn)
        },
    )
    .unwrap();
    res
}

fn part1(puzzle: &Matrix<u32>) -> u32 {
    solve(puzzle, 1, 3)
}

fn part2(puzzle: &Matrix<u32>) -> u32 {
    solve(puzzle, 4, 10)
}

fn main() {
    let puzzle = parse(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
