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

    // For each tree, for each tree that's lower and righter, check the other corners

    let mut squares: u64 = 0;

    for tl_row in 0..(trees.len() - 1) {
        let tl_row_trees = trees.get(tl_row).unwrap();
        // println!("TL row trees: {tl_row_trees:?}");
        for tl_tree in tl_row_trees {
            // println!("Checking: {tl_tree}");
            for br_row in (tl_row + 1)..(trees.len()) {
                let br_row_trees = trees.get(br_row).unwrap();
                // println!("\tBR row trees: {br_row_trees:?}");
                if br_row_trees.binary_search(tl_tree).is_err() {
                    // println!("\t  Rejected due to no BL corner");
                    continue;
                }
                br_row_trees
                    .iter()
                    .rev()
                    .take_while(|x| x > &tl_tree)
                    .for_each(|br_tree| {
                        // println!("\t\tChecking {br_tree}");
                        if tl_row_trees.contains(br_tree) {
                            // println!(
                            //     "\t({tl_tree},{tl_row}) <-> ({br_tree},{br_row}) is a rectangle"
                            // );
                            if (br_row - tl_row) == (br_tree - tl_tree) {
                                // println!(
                                //     "\t\t({tl_tree},{tl_row}) <-> ({br_tree},{br_row}) is a square"
                                // );
                                squares += 1;
                            }
                        }
                    });
            }
        }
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
