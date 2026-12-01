advent_of_code::solution!(1);
use nohash_hasher::NoHashHasher; // Saves ~20% over default hashing algo
use std::{collections::HashMap, hash::BuildHasherDefault};

pub fn part_one(input: &str) -> Option<u64> {
    // String -> list of u64; panics on invalid input
    let ids = input
        .lines()
        .map(|x| x.parse::<u64>().expect("Value was not a valid u64"));

    // Count using a HashMap
    let mut counts: HashMap<u64, u64, BuildHasherDefault<NoHashHasher<u64>>> =
        HashMap::with_hasher(BuildHasherDefault::default());

    // Update if present, insert if not
    ids.for_each(|id| {
        if let Some(count) = counts.get_mut(&id) {
            *count += 1;
        } else {
            counts.insert(id, 1);
        }
    });

    // Collect vec of k:v pairs
    let mut total_count: Vec<(&u64, &u64)> = counts.iter().collect();

    // 3 rounds of selection sort
    for round in 0..3 {
        for i in (round..(total_count.len() - 1)).rev() {
            if total_count[i + 1].1 > total_count[i].1 {
                total_count.swap(i, i + 1);
            }
        }
    }

    // Product of the first 3 items

    Some(total_count[0].0 * total_count[1].0 * total_count[2].0)
}

// Identical to part 1 but > becomes < for the selection sort
pub fn part_two(input: &str) -> Option<u64> {
    // String -> list of u64; panics on invalid input
    let ids = input
        .lines()
        .map(|x| x.parse::<u64>().expect("Value was not a valid u64"));

    // Count using a HashMap
    let mut counts: HashMap<u64, u64, BuildHasherDefault<NoHashHasher<u64>>> =
        HashMap::with_hasher(BuildHasherDefault::default());

    // Update if present, insert if not
    ids.for_each(|id| {
        if let Some(count) = counts.get_mut(&id) {
            *count += 1;
        } else {
            counts.insert(id, 1);
        }
    });

    // Collect vec of k:v pairs
    let mut total_count: Vec<(&u64, &u64)> = counts.iter().collect();

    // 3 rounds of selection sort
    for round in 0..3 {
        for i in (round..(total_count.len() - 1)).rev() {
            if total_count[i + 1].1 < total_count[i].1 {
                total_count.swap(i, i + 1);
            }
        }
    }

    // Product of the first 3 items

    Some(total_count[0].0 * total_count[1].0 * total_count[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
