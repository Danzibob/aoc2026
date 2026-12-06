use std::str::FromStr;

use nohash_hasher::IntSet;

use crate::Instruction::*;

advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Instruction {
    Concat(u64),
    Mult(u64),
    Div(u64),
    Map { from: u64, to: u64 },
    Oct,
    Bksp,
}

fn byte_to_digit(b: &u8) -> Result<u64, &str> {
    let ch = *b as char;
    (*b as char)
        .to_digit(10)
        .map(|x| x as u64)
        .ok_or("Invalid digit")
}

fn operate(v: u64, i: Instruction) -> u64 {
    match i {
        Concat(a) => v * 10 + a,
        Mult(a) => v * a,
        Div(a) => v / a,
        Map { from: a, to: b } => v
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse::<u64>()
            .unwrap(),
        Oct => format!("{:o}", v).parse::<u64>().unwrap(),
        Bksp => v / 10,
    }
}

fn operate_limited(v: u64, i: Instruction) -> Option<u64> {
    let result = operate(v, i);
    if result > 9999 { None } else { Some(result) }
}

impl FromStr for Instruction {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.as_bytes() {
            b"oct" => Ok(Oct),
            b"bksp" => Ok(Bksp),
            [b'*', a] => Ok(Mult(byte_to_digit(a)?)),
            [b'/', a] => Ok(Div(byte_to_digit(a)?)),
            [a, b'-', b'>', b] => Ok(Map {
                from: byte_to_digit(a)?,
                to: byte_to_digit(b)?,
            }),
            [a] => Ok(Concat(byte_to_digit(a)?)),
            _ => Err("Invalid instruction format".to_owned()),
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Instruction> {
    input
        .split(" ")
        .map(|x| {
            Instruction::from_str(
                x.trim()
                    .strip_prefix("[")
                    .expect("No left brace found")
                    .strip_suffix("]")
                    .expect("No right brace found"),
            )
            .expect("Failed parsing")
        })
        .collect::<Vec<Instruction>>()
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);
    // println!("Buttons: {buttons:?}");
    let mut reachable: IntSet<u64> = Default::default();
    reachable.insert(0);
    for _round in 0..3 {
        for n in reachable.clone() {
            for button in buttons.iter() {
                reachable.insert(operate(n, *button));
            }
        }
        // println!("Reachable [{_round}]: {reachable:?}");
    }
    Some(reachable.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);
    // println!("Buttons: {buttons:?}");
    let mut reached: IntSet<u64> = Default::default();
    reached.insert(0);
    let mut fresh: IntSet<u64> = Default::default();

    loop {
        // Create the "fresh" list by trying everything on everything
        for n in reached.clone() {
            for button in buttons.iter() {
                if let Some(v) = operate_limited(n, *button) {
                    fresh.insert(v);
                }
            }
        }
        // If all the new fresh items were already reached, break
        let pre_union = reached.len();
        reached.extend(&fresh);
        let post_union = reached.len();
        if pre_union == post_union {
            break;
        } else {
            println!("{post_union}");
        }
    }

    Some(reached.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
