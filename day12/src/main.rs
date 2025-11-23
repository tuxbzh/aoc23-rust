use cached::proc_macro::cached;

#[cached(
    key = "String",
    convert = r#"{format!("{:?}:{:?}:{}:{}", row, groups, current_group, num_contiguous)}"#
)]
fn solve(row: &[u8], groups: &[usize], current_group: usize, num_contiguous: usize) -> u64 {
    if row.is_empty() {
        if num_contiguous != 0 {
            if (num_contiguous == groups[current_group]) && (current_group == groups.len() - 1) {
                return 1;
            }
            return 0;
        }
        if current_group == groups.len() {
            return 1;
        }
        return 0;
    }

    if row[0] == b'.' {
        if num_contiguous != 0 {
            if num_contiguous == groups[current_group] {
                return solve(&row[1..], groups, current_group + 1, 0);
            }
            return 0;
        }
        return solve(&row[1..], groups, current_group, 0);
    }

    if row[0] == b'#' {
        if current_group >= groups.len() {
            return 0;
        }
        if num_contiguous >= groups[current_group] {
            return 0;
        }
        return solve(&row[1..], groups, current_group, num_contiguous + 1);
    }

    if row[0] == b'?' {
        // Case 1: treat as .
        let case1 = if num_contiguous != 0 {
            if num_contiguous == groups[current_group] {
                solve(&row[1..], groups, current_group + 1, 0)
            } else {
                0
            }
        } else {
            solve(&row[1..], groups, current_group, 0)
        };

        // Case 2: treat as #
        let case2 = if current_group >= groups.len() {
            0
        } else if num_contiguous >= groups[current_group] {
            0
        } else {
            solve(&row[1..], groups, current_group, num_contiguous + 1)
        };

        return case1 + case2;
    }

    unreachable!()
}

#[test]
fn test_solve() {
    assert_eq!(solve("???.###".as_bytes(), &[1, 1, 3], 0, 0), 1);
    assert_eq!(solve(".??..??...?##.".as_bytes(), &[1, 1, 3], 0, 0), 4);
    assert_eq!(solve("?#?#?#?#?#?#?#?".as_bytes(), &[1, 3, 1, 6], 0, 0), 1);
    assert_eq!(solve("????.#...#...".as_bytes(), &[4, 1, 1], 0, 0), 1);
    assert_eq!(solve("????.######..#####.".as_bytes(), &[1, 6, 5], 0, 0), 4);
    assert_eq!(solve("?###????????".as_bytes(), &[3, 2, 1], 0, 0), 10);
}

fn part1(input: &str) -> u64 {
    input
        .lines()
        .map(|l| {
            let mut sp = l.split_whitespace();
            let s = sp.next().unwrap();
            let g = sp.next().unwrap();
            let groups = g
                .split(',')
                .map(|gs| gs.parse::<usize>().unwrap())
                .collect::<Vec<_>>();
            solve(s.as_bytes(), &groups, 0, 0)
        })
        .sum()
}

fn part2(input: &str) -> u64 {
    input
        .lines()
        .map(|l| {
            let mut sp = l.split_whitespace();
            let s = sp.next().unwrap();
            let mut full_string = s.to_owned();
            for _ in 0..4 {
                full_string.push('?');
                full_string.extend(s.chars());
            }
            let g = sp.next().unwrap();
            let groups = g
                .split(',')
                .map(|gs| gs.parse::<usize>().unwrap())
                .collect::<Vec<_>>();
            let mut full_groups = groups.clone();
            for _ in 0..4 {
                full_groups.extend(groups.clone());
            }
            solve(full_string.as_bytes(), &full_groups, 0, 0)
        })
        .sum()
}

#[test]
fn test_part2() {
    assert_eq!(part2("???.### 1,1,3\n.??..??...?##. 1,1,3\n?#?#?#?#?#?#?#? 1,3,1,6\n????.#...#... 4,1,1\n????.######..#####. 1,6,5\n?###???????? 3,2,1"), 525152);
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
