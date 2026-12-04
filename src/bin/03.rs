use rayon::prelude::*;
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
                let both_corners_present = trees
                    .get(btm_row)
                    .is_some_and(|row| row.contains(tl) && row.contains(tr));

                acc + u64::from(both_corners_present)
            });
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    // I _think_ we should be checking 2nd corners that are
    // directly right, right and up, and directly up
    // This means the other two corners won't underflow
    // right 2 up 1 means the next corner is down 2 right 1
    // and the last is right 2 up 1 from there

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

    // Also parse into a Vec<Vec<bool>> for eacy membership checks
    let trees_bool = input
        .lines()
        .map(|line| line.trim().chars().map(|v| v == '#').collect::<Vec<bool>>())
        .collect::<Vec<_>>();

    // println!("{trees:?}");
    let total_squares = trees
        .par_iter()
        .enumerate()
        .map(|(init_row, init_row_trees)| {
            init_row_trees
                .iter()
                .map(|init_tree| {
                    let mut squares: u64 = 0;
                    // we need to check this row and all rows above where x is less than this tree
                    for (other_row, other_row_trees) in trees[0..(init_row)].iter().enumerate() {
                        for other_tree in other_row_trees.iter().filter(|&x| x >= init_tree) {
                            // Calculate where the corners are and check if there's trees there
                            let diff_right = other_tree - init_tree;
                            let diff_up = init_row - other_row;
                            let third_row = init_row + diff_right;
                            let third_tree = init_tree + diff_up;
                            let third_exists = trees_bool
                                .get(third_row)
                                .is_some_and(|row| row.get(third_tree).is_some_and(|t| *t));
                            if !third_exists {
                                continue;
                            }
                            let fourth_row = third_row - diff_up;
                            let fourth_tree = third_tree + diff_right;
                            let fourth_exists = trees_bool
                                .get(fourth_row)
                                .is_some_and(|row| row.get(fourth_tree).is_some_and(|t| *t));
                            if !fourth_exists {
                                continue;
                            }
                            squares += 1;
                        }
                    }
                    squares
                })
                .sum::<u64>()
        })
        .sum::<u64>();

    Some(total_squares)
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
        assert_eq!(result, Some(5));
    }
}
