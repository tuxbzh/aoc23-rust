use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone)]
enum ModuleType {
    FlipFlop(bool),
    Conjunction(HashMap<String, bool>),
}

impl ModuleType {
    fn process_pulse(&mut self, pulse: bool, from: &str) -> Option<bool> {
        match self {
            Self::FlipFlop(state) => {
                if pulse {
                    None
                } else {
                    *state = !*state;
                    Some(*state)
                }
            }
            Self::Conjunction(state) => {
                let s = state.get_mut(from).unwrap();
                *s = pulse;
                Some(state.values().any(|v| !*v))
            }
        }
    }
}

#[derive(Debug, Clone)]
struct Module {
    mod_type: ModuleType,
    outputs: Vec<String>,
}

#[derive(Debug, Clone)]
struct Puzzle {
    modules: HashMap<String, Module>,
    broadcaster_outputs: Vec<String>,
}

impl Puzzle {
    fn process_button_push(&mut self) -> (u64, u64) {
        let (mut low, mut high) = (1, 0);
        let mut pulses: VecDeque<(bool, String, String)> = self
            .broadcaster_outputs
            .iter()
            .map(|bo| (false, "broadcaster".to_owned(), bo.clone()))
            .collect();

        low += pulses.len() as u64;

        while let Some((pulse, from, to)) = pulses.pop_front() {
            //println!("{} -{}-> {}", &from, pulse, &to);
            if let Some(module) = self.modules.get_mut(&to) {
                if let Some(result_pulse) = module.mod_type.process_pulse(pulse, &from) {
                    for out in &module.outputs {
                        pulses.push_back((result_pulse, to.clone(), out.clone()));
                        if result_pulse {
                            high += 1;
                        } else {
                            low += 1;
                        }
                    }
                }
            }
        }

        (low, high)
    }

    fn detect_cycles(&mut self) -> Option<usize> {
        let mut res = None;
        let mut pulses: VecDeque<(bool, String, String)> = self
            .broadcaster_outputs
            .iter()
            .map(|bo| (false, "broadcaster".to_owned(), bo.clone()))
            .collect();

        while let Some((pulse, from, to)) = pulses.pop_front() {
            if from == "vm" && pulse {
                res = Some(0);
            }
            if from == "lm" && pulse {
                res = Some(1);
            }
            if from == "jd" && pulse {
                res = Some(2);
            }
            if from == "fv" && pulse {
                res = Some(3);
            }
            //println!("{} -{}-> {}", &from, pulse, &to);
            if let Some(module) = self.modules.get_mut(&to) {
                if let Some(result_pulse) = module.mod_type.process_pulse(pulse, &from) {
                    for out in &module.outputs {
                        pulses.push_back((result_pulse, to.clone(), out.clone()));
                    }
                }
            }
        }
        res
    }
}

fn parse(input: &str) -> Puzzle {
    let mut modules: HashMap<String, Module> = HashMap::new();
    let mut broadcaster_outputs: Vec<String> = Vec::new();

    for line in input.lines() {
        let (l, r) = line.split_once(" -> ").unwrap();
        let outputs = r.split(", ").map(|d| d.to_owned()).collect::<Vec<_>>();
        if l == "broadcaster" {
            broadcaster_outputs = outputs;
        } else {
            let mut iter_l = l.chars();
            let mod_type = iter_l.next().unwrap();
            let module_name = iter_l.collect::<String>();
            let module_type = match mod_type {
                '%' => ModuleType::FlipFlop(false),
                '&' => ModuleType::Conjunction(HashMap::new()),
                _ => unreachable!(),
            };
            modules.insert(
                module_name,
                Module {
                    mod_type: module_type,
                    outputs,
                },
            );
        }
    }

    // Initialize conjunction modules
    let mut conjunction_inputs: HashMap<String, Vec<String>> = HashMap::new();

    for (module_name, module) in &modules {
        for output in &module.outputs {
            if !modules.contains_key(output) {
                continue;
            }
            if matches!(
                modules.get(output).unwrap().mod_type,
                ModuleType::Conjunction(_)
            ) {
                conjunction_inputs
                    .entry(output.clone())
                    .or_default()
                    .push(module_name.clone());
            }
        }
    }

    for (module_name, inputs) in conjunction_inputs {
        match &mut modules.get_mut(&module_name).unwrap().mod_type {
            ModuleType::Conjunction(ref mut state) => {
                state.extend(inputs.iter().map(|i| (i.clone(), false)))
            }
            _ => unreachable!(),
        }
    }

    Puzzle {
        modules,
        broadcaster_outputs,
    }
}

fn part1(puzzle: &mut Puzzle) -> u64 {
    let (mut low, mut high) = (0, 0);
    for _ in 0..1000 {
        let (l, h) = puzzle.process_button_push();
        low += l;
        high += h;
    }
    low * high
}

fn part2(puzzle: &mut Puzzle) -> u64 {
    let mut n = 0;
    let mut cycles = [0; 4];
    loop {
        n += 1;
        if let Some(i) = puzzle.detect_cycles() {
            if cycles[i] == 0 {
                cycles[i] = n;

                if (cycles[0] != 0) && (cycles[1] != 0) && (cycles[2] != 0) && (cycles[3] != 0) {
                    break;
                }
            }
        }
    }
    num_integer::lcm(
        cycles[0],
        num_integer::lcm(cycles[1], num_integer::lcm(cycles[2], cycles[3])),
    )
}

#[test]
fn test_part1() {
    let mut puzzle = parse(include_str!("../input_test1"));
    assert_eq!(part1(&mut puzzle), 32000000);
    let mut puzzle = parse(include_str!("../input_test2"));
    assert_eq!(part1(&mut puzzle), 11687500);
}

fn main() {
    let input = include_str!("../input");
    let mut puzzle = parse(input);
    println!("Part 1 = {}", part1(&mut puzzle.clone()));
    println!("Part 2 = {}", part2(&mut puzzle));
}
