use std::{cmp::Ordering, convert::Infallible, str::FromStr};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum HandType {
    HighCard,
    OnePair,
    TwoPair,
    ThreeKind,
    FullHouse,
    FourKind,
    FiveKind,
}

fn card_value(card: char) -> u32 {
    match card {
        'A' => 14,
        'K' => 13,
        'Q' => 12,
        'J' => 11,
        'T' => 10,
        c => c.to_digit(10).unwrap(),
    }
}

fn card_value2(card: char) -> u32 {
    match card {
        'J' => 1,
        c => card_value(c),
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Hand(String);

impl PartialOrd for Hand {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Hand {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.0 == other.0 {
            return Ordering::Equal;
        }
        if self.get_type() != other.get_type() {
            return self.get_type().cmp(&other.get_type());
        }
        self.0
            .chars()
            .zip(other.0.chars())
            .find_map(|(c, o)| (c != o).then_some(card_value(c).cmp(&card_value(o))))
            .unwrap()
    }
}

#[test]
fn test_card_ord() {
    assert_eq!(
        Hand("2AAAA".to_owned()).cmp(&Hand("33332".to_owned())),
        Ordering::Less
    );
    assert_eq!(
        Hand("77788".to_owned()).cmp(&Hand("77888".to_owned())),
        Ordering::Less
    );
    assert_eq!(
        Hand("23456".to_owned()).cmp(&Hand("AAAAA".to_owned())),
        Ordering::Less
    );
}

impl FromStr for Hand {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Hand(s.to_owned()))
    }
}

impl Hand {
    fn get_type(&self) -> HandType {
        let mut cards: Vec<(char, u32)> = Vec::new();
        for card in self.0.chars() {
            if let Some(x) = cards.iter_mut().find(|(c, _)| *c == card) {
                x.1 += 1;
            } else {
                cards.push((card, 1));
            }
        }
        cards.sort_unstable_by_key(|(_, i)| 5 - *i);
        if cards[0].1 == 5 {
            return HandType::FiveKind;
        }
        if cards[0].1 == 4 {
            return HandType::FourKind;
        }
        if (cards[0].1 == 3) && (cards[1].1 == 2) {
            return HandType::FullHouse;
        }
        if cards[0].1 == 3 {
            return HandType::ThreeKind;
        }
        if (cards[0].1 == 2) && (cards[1].1 == 2) {
            return HandType::TwoPair;
        }
        if cards[0].1 == 2 {
            return HandType::OnePair;
        }
        HandType::HighCard
    }

    fn get_type2(&self) -> HandType {
        let mut cards: Vec<(char, u32)> = Vec::new();
        let mut num_j = 0;
        for card in self.0.chars() {
            if card == 'J' {
                num_j += 1;
                continue;
            }
            if let Some(x) = cards.iter_mut().find(|(c, _)| *c == card) {
                x.1 += 1;
            } else {
                cards.push((card, 1));
            }
        }
        cards.sort_unstable_by_key(|(_, i)| 5 - *i);
        if num_j == 5 {
            return HandType::FiveKind;
        }
        cards[0].1 += num_j;
        if cards[0].1 == 5 {
            return HandType::FiveKind;
        }
        if cards[0].1 == 4 {
            return HandType::FourKind;
        }
        if (cards[0].1 == 3) && (cards[1].1 == 2) {
            return HandType::FullHouse;
        }
        if cards[0].1 == 3 {
            return HandType::ThreeKind;
        }
        if (cards[0].1 == 2) && (cards[1].1 == 2) {
            return HandType::TwoPair;
        }
        if cards[0].1 == 2 {
            return HandType::OnePair;
        }
        HandType::HighCard
    }

    fn cmp2(&self, other: &Self) -> Ordering {
        if self.0 == other.0 {
            return Ordering::Equal;
        }
        if self.get_type2() != other.get_type2() {
            return self.get_type2().cmp(&other.get_type2());
        }
        self.0
            .chars()
            .zip(other.0.chars())
            .find_map(|(c, o)| (c != o).then_some(card_value2(c).cmp(&card_value2(o))))
            .unwrap()
    }
}

#[test]
fn test_card_type() {
    assert_eq!(Hand("AAAAA".to_owned()).get_type(), HandType::FiveKind);
    assert_eq!(Hand("AA8AA".to_owned()).get_type(), HandType::FourKind);
    assert_eq!(Hand("23332".to_owned()).get_type(), HandType::FullHouse);
    assert_eq!(Hand("TTT98".to_owned()).get_type(), HandType::ThreeKind);
    assert_eq!(Hand("23432".to_owned()).get_type(), HandType::TwoPair);
    assert_eq!(Hand("A23A4".to_owned()).get_type(), HandType::OnePair);
    assert_eq!(Hand("23456".to_owned()).get_type(), HandType::HighCard);
}

fn parse_input(input: &str) -> Vec<(Hand, u32)> {
    input
        .lines()
        .map(|l| {
            let (l, r) = l.split_once(' ').unwrap();
            (l.parse::<Hand>().unwrap(), r.parse::<u32>().unwrap())
        })
        .collect()
}

fn part1(puzzle: &mut [(Hand, u32)]) -> u32 {
    puzzle.sort_unstable();
    puzzle
        .iter()
        .enumerate()
        .map(|(n, (_, bid))| (n as u32 + 1) * bid)
        .sum()
}

fn part2(puzzle: &mut [(Hand, u32)]) -> u32 {
    puzzle.sort_unstable_by(|a, b| a.0.cmp2(&b.0));
    puzzle
        .iter()
        .enumerate()
        .map(|(n, (_, bid))| (n as u32 + 1) * bid)
        .sum()
}

fn main() {
    let input = include_str!("../input");
    let mut puzzle = parse_input(input);
    println!("Part 1 = {}", part1(&mut puzzle));
    println!("Part 2 = {}", part2(&mut puzzle));
}
