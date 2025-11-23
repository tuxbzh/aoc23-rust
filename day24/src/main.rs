use itertools::Itertools;
use z3::{
    ast::{Ast, Int, Real},
    Config, Context, SatResult, Solver,
};

fn part1(puzzle: &[(i64, i64, i64, i64, i64, i64)], start: f64, end: f64) -> usize {
    puzzle
        .iter()
        .tuple_combinations::<(_, _)>()
        .filter(|&(hs1, hs2)| {
            let x1 = hs1.0;
            let y1 = hs1.1;
            let x2 = x1 + hs1.3;
            let y2 = y1 + hs1.4;

            let x3 = hs2.0;
            let y3 = hs2.1;
            let x4 = x3 + hs2.3;
            let y4 = y3 + hs2.4;

            // cf. https://en.wikipedia.org/wiki/Line%E2%80%93line_intersection
            let denom = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);
            if denom == 0 {
                return false;
            }

            let t0 = (x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4);
            let u0 = (x1 - x3) * (y1 - y2) - (y1 - y3) * (x1 - x2);

            let t = t0 as f64 / denom as f64;
            let u = u0 as f64 / denom as f64;

            if (t < 0.0) || (u < 0.0) {
                return false;
            }

            let inter_x = x1 as f64 + t * (x2 - x1) as f64;
            let inter_y = y1 as f64 + t * (y2 - y1) as f64;

            (inter_x >= start) && (inter_x <= end) && (inter_y >= start) && (inter_y <= end)
        })
        .count()
}

fn part2(puzzle: &[(i64, i64, i64, i64, i64, i64)]) -> Option<i64> {
    let cfg = Config::new();
    let ctx = Context::new(&cfg);

    let start_x = Real::new_const(&ctx, "x");
    let start_y = Real::new_const(&ctx, "y");
    let start_z = Real::new_const(&ctx, "z");

    let start_vx = Real::new_const(&ctx, "vx");
    let start_vy = Real::new_const(&ctx, "vy");
    let start_vz = Real::new_const(&ctx, "vz");

    let solver = Solver::new(&ctx);

    for (i, &(x, y, z, vx, vy, vz)) in puzzle.iter().enumerate() {
        let t = Real::new_const(&ctx, format!("t{i}"));
        let xx = Real::from_int(&Int::from_i64(&ctx, x));
        let yy = Real::from_int(&Int::from_i64(&ctx, y));
        let zz = Real::from_int(&Int::from_i64(&ctx, z));
        let vxx = Real::from_int(&Int::from_i64(&ctx, vx));
        let vyy = Real::from_int(&Int::from_i64(&ctx, vy));
        let vzz = Real::from_int(&Int::from_i64(&ctx, vz));

        solver.assert(&t.ge(&Real::from_real(&ctx, 0, 1)));
        solver.assert(&(&start_x + (&start_vx * &t))._eq(&(&xx + (&vxx * &t))));
        solver.assert(&(&start_y + (&start_vy * &t))._eq(&(&yy + (&vyy * &t))));
        solver.assert(&(&start_z + (&start_vz * &t))._eq(&(&zz + (&vzz * &t))));
    }

    if matches!(solver.check(), SatResult::Sat) {
        let model = solver.get_model().unwrap();
        let rx = model.eval(&start_x, true).unwrap();
        let ry = model.eval(&start_y, true).unwrap();
        let rz = model.eval(&start_z, true).unwrap();

        let rrx = rx.as_real().unwrap().0;
        let rry = ry.as_real().unwrap().0;
        let rrz = rz.as_real().unwrap().0;

        return Some(rrx + rry + rrz);
    }

    None
}

#[test]
fn test_part1() {
    let input = "19, 13, 30 @ -2,  1, -2\n18, 19, 22 @ -1, -1, -2\n20, 25, 34 @ -2, -2, -4\n12, 31, 28 @ -1, -2, -1\n20, 19, 15 @  1, -5, -3";
    let puzzle = parse(input);
    assert_eq!(part1(&puzzle, 7.0, 27.0), 2);
}

fn parse(input: &str) -> Vec<(i64, i64, i64, i64, i64, i64)> {
    input
        .lines()
        .map(|l| {
            let mut sp = l.split(&[',', '@'][..]);
            (
                sp.next().unwrap().trim().parse::<i64>().unwrap(),
                sp.next().unwrap().trim().parse::<i64>().unwrap(),
                sp.next().unwrap().trim().parse::<i64>().unwrap(),
                sp.next().unwrap().trim().parse::<i64>().unwrap(),
                sp.next().unwrap().trim().parse::<i64>().unwrap(),
                sp.next().unwrap().trim().parse::<i64>().unwrap(),
            )
        })
        .collect()
}

fn main() {
    let puzzle = parse(include_str!("../input"));
    println!(
        "Part 1 = {}",
        part1(&puzzle, 200000000000000.0, 400000000000000.0)
    );
    println!("Part 2 = {}", part2(&puzzle).unwrap());
}
