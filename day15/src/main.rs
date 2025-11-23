fn hash(s: &str) -> u32 {
    s.bytes().fold(0u32, |mut state, c| {
        state += c as u32;
        state *= 17;
        state %= 256;
        state
    })
}

fn part1(s: &str) -> u32 {
    s.trim_end().split(',').map(hash).sum()
}

fn part2(s: &str) -> u32 {
    let mut boxes: Vec<Vec<(&str, u32)>> = vec![Vec::new(); 256];
    s.trim_end().split(',').for_each(|op| {
        if let Some(label) = op.strip_suffix('-') {
            let nbox = hash(label);
            boxes[nbox as usize].retain(|(l, _)| l != &label);
        } else {
            let mut sp = op.split('=');
            let label = sp.next().unwrap();
            let nbox = hash(label);
            let focal = sp.next().unwrap().parse::<u32>().unwrap();
            let mut found = false;
            for (lens_lab, lens_foc) in &mut boxes[nbox as usize] {
                if lens_lab == &label {
                    found = true;
                    *lens_foc = focal;
                    break;
                }
            }
            if !found {
                boxes[nbox as usize].push((label, focal));
            }
        }
    });

    boxes
        .iter()
        .enumerate()
        .map(|(bn, b)| {
            (bn + 1) as u32
                * b.iter()
                    .enumerate()
                    .map(|(ln, (_, f))| f * (ln + 1) as u32)
                    .sum::<u32>()
        })
        .sum()
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", part1(input));
    println!("Part 2 = {}", part2(input));
}
