use nohash_hasher::{IntMap, IntSet};

advent_of_code::solution!(6);

fn parse_links(input: &str) -> IntMap<u64, IntSet<u64>> {
    let mut links: IntMap<u64, IntSet<u64>> = Default::default();
    for line in input.lines() {
        let (a, rest) = line.split_once("-").unwrap();
        let from = a.parse::<u64>().unwrap();
        let to = rest
            .split(",")
            .map(|x| x.parse::<u64>().unwrap())
            .collect::<IntSet<u64>>();
        // Reverse links
        for node in &to {
            if links.contains_key(&node) {
                links.get_mut(&node).unwrap().insert(from);
            } else {
                links.insert(*node, IntSet::from_iter([from]));
            }
        }
        // Forward links
        if links.contains_key(&from) {
            links.get_mut(&from).unwrap().extend(to)
        } else {
            links.insert(from, to);
        }
    }
    links
}

pub fn part_one(input: &str) -> Option<u64> {
    // We should probably locate the corners, then edges, then fill in from there
    // therefore we gotta collate and count all the links
    let links = parse_links(input);
    // // println!("Links: {links:?}");

    // Select the corners / edges / middle by num of links
    let (mut fully_connected, mut edges, mut corners) = (
        IntSet::<u64>::default(),
        IntSet::<u64>::default(),
        IntSet::<u64>::default(),
    );
    for (k, v) in &links {
        match v.len() {
            4 => fully_connected.insert(*k),
            3 => edges.insert(*k),
            2 => corners.insert(*k),
            _ => false,
        };
    }

    // println!("Corners: {corners:?}");

    // Since we can't just go "down" in the middle of the grid
    // we need to fill out at least the top 1/4 to find the middle,
    // but also reach one opposite corner to find the grid size

    // Let's first walk the whole top edge

    let mut current_node = corners.iter().next().unwrap();
    let mut top_edge: Vec<u64> = vec![];
    loop {
        let current_links = links.get(current_node).unwrap();
        if let Some(next_edge) = current_links
            .iter()
            .filter(|x| edges.contains(x) && !(top_edge.last() == Some(*x)))
            .next()
        {
            top_edge.push(*current_node);
            current_node = next_edge;
        } else if let Some(next_corner) = current_links
            .iter()
            .filter(|x| corners.contains(x) && !(top_edge.last() == Some(*x)))
            .next()
        {
            top_edge.push(*current_node);
            top_edge.push(*next_corner);
            break;
        }
    }

    // println!("Top Edge: {top_edge:?}");

    // We know a dimension now so let's work out the side lenths
    let width = top_edge.len();
    let height = links.len() / width;
    // println!("Dimensions: {width}x{height}");

    // we have to build out to half the width and height
    let w_to_mid = (width + 1) / 2;
    let h_to_mid = (height + 1) / 2;

    // Now we can allocate the grid, pre-populate with the top edge,
    // and fill in row by row
    let mut grid = vec![vec![0u64; w_to_mid]; h_to_mid];
    grid[0].copy_from_slice(&top_edge[0..w_to_mid]);

    // Fill in the leading edge first since that's special
    grid[1][0] = *links
        .get(&grid[0][0])
        .unwrap()
        .iter()
        .filter(|x| *x != &grid[0][1])
        .next()
        .unwrap();
    for i in 2..h_to_mid {
        let candidates = links.get(&grid[i - 1][0]).unwrap();
        grid[i][0] = *candidates
            .iter()
            .filter(|x| (**x != grid[i - 2][0]) && edges.contains(*x))
            .next()
            .unwrap();
    }

    // Now we place in the fully connected values
    for i in 1..h_to_mid {
        for j in 1..w_to_mid {
            let a = links.get(&grid[i - 1][j]).unwrap();
            let b = links.get(&grid[i][j - 1]).unwrap();
            let candidates = a.intersection(b);
            grid[i][j] = *candidates
                .filter(|x| **x != grid[i - 1][j - 1])
                .next()
                .unwrap();
        }
    }

    // println!("{grid:?}");

    // and finally... extract the center value

    Some(grid[h_to_mid - 1][w_to_mid - 1])
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
