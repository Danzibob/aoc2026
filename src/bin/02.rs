use nohash_hasher::IntSet;

advent_of_code::solution!(2);

fn to_int(c: char) -> Option<usize> {
    match c {
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        'r' => Some(6),
        _ => None,
    }
}

const GROUP_SIZE: usize = 6;

fn travel<T: Iterator<Item = char>>(input: T) -> usize {
    input.fold(0, |acc: usize, c: char| {
        let current_waypoint = acc % GROUP_SIZE;
        let next_waypoint = to_int(c).unwrap();
        // Check if we're skipping to the next group
        if next_waypoint <= current_waypoint {
            acc + GROUP_SIZE - (current_waypoint - next_waypoint)
        } else {
            acc + next_waypoint - current_waypoint
        }
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    // Within group:            Out of group:
    // 012345012345 (1 -> 5)    012345012345 (5 -> 1)
    //  ^   ^   (4)                  ^ ^ (2)
    // Add dest - current       Add (groupsize - (current-dest))

    Some(travel(input.trim().chars()) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Program will always be sorted into rrrvvvbbbgggyyyooo
    // So if all letters are present the answer is 6n - 5

    // If less are present then we may have a larger gap
    // e.g. r -> b is 4 (-2) instead of r -> v being 5 (-1)
    // one letter missing would look like:
    //      r|v| |g|y|o (-1, -2, -1, -1)
    //  OR   |v|b|g|y|o (-1, -1, -1, -1, -1)
    //  OR  r|v|b|g|y   (-1, -1, -1, -1)

    // Seems like we need to extract the uniques, sort them,
    // then run the part 1 algorithm on that subset
    // Then our answer is 6(n-subset) + part1(subset)

    // On the example `rybryb`:
    // subset: rby -> part1(rby) = 14
    // len(rybryb) - len(ryb) = 3
    // 6(3) + 14 = 32

    let input_trimmed = input.trim();
    let n = input_trimmed.len();
    let mut unique_waypoints = input_trimmed
        .chars()
        .map(|c| c as u32)
        .collect::<IntSet<u32>>()
        .into_iter()
        .map(|n| char::from_u32(n).unwrap())
        .collect::<Vec<char>>();
    unique_waypoints.sort_by_key(|&c| GROUP_SIZE - to_int(c).unwrap());
    let s = unique_waypoints.len();
    Some((6 * (n - s) + travel(unique_waypoints.into_iter())) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&"rybryb");
        assert_eq!(result, Some(32));
    }
}
