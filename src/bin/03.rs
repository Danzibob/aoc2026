advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    // parse into a vec of rows of tree coords  #.#
    // e.g. [[0,2], [], [0,1,2]]  <---------->  ...
    let trees = input //                        ###
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .enumerate()
                .filter_map(move |(i, v)| if v == '#' { Some(i) } else { None })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    // println!("{trees:?}");

    let mut squares: u64 = 0;
    for (top_row, top_row_trees) in trees.split_last()?.1.iter().enumerate() {
        // We want to check each pair of trees in the row
        squares += top_row_trees
            .iter()
            .enumerate()
            .flat_map(|(i, tl)| top_row_trees[(i + 1)..].iter().map(move |tr| (tl, tr)))
            .fold(0u64, |acc, (tl, tr)| {
                // Check the gap, then look in that row
                let gap = tr - tl;
                let btm_row = top_row + gap;
                let both_corners_present = trees.get(btm_row).is_some_and(|row| {
                    row.binary_search(tl).is_ok() && row.binary_search(tr).is_ok()
                });

                acc + u64::from(both_corners_present)
            });
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
