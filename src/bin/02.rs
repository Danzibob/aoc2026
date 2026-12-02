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

pub fn part_one(input: &str) -> Option<u64> {
    // Within group:            Out of group:
    // 012345012345 (1 -> 5)    012345012345 (5 -> 1)
    //  ^   ^   (4)                  ^ ^ (2)
    // Add dest - current       Add (groupsize - (current-dest))

    let mut distance = 0;
    input.trim().chars().for_each(|c| {
        let current_waypoint = distance % GROUP_SIZE;
        let next_waypoint = to_int(c).unwrap();
        // Check if we're skipping to the next group
        if next_waypoint <= current_waypoint {
            distance += GROUP_SIZE - (current_waypoint - next_waypoint);
        } else {
            distance += next_waypoint - current_waypoint;
        }
    });
    Some(distance as u64)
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

    // Alteratively we could just sort the list and run the whole
    // thing through part1 which seems easier so imma do that

    let mut waypoints = input.trim().chars().collect::<Vec<char>>();
    waypoints.sort_by_cached_key(|&c| GROUP_SIZE - to_int(c).unwrap());
    // We want descending order(red first)
    part_one(&(waypoints.iter().cloned().collect::<String>() + "\n"))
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
