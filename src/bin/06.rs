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
    let (mut edges, mut corners) = (IntSet::<u64>::default(), IntSet::<u64>::default());
    for (k, v) in &links {
        match v.len() {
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
            .find(|x| edges.contains(x) && !(top_edge.last() == Some(*x)))
        {
            top_edge.push(*current_node);
            current_node = next_edge;
        } else if let Some(next_corner) = current_links
            .iter()
            .find(|x| corners.contains(x) && !(top_edge.last() == Some(*x)))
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
        .find(|x| *x != &grid[0][1])
        .unwrap();
    for i in 2..h_to_mid {
        let candidates = links.get(&grid[i - 1][0]).unwrap();
        grid[i][0] = *candidates
            .iter()
            .find(|x| (**x != grid[i - 2][0]) && edges.contains(*x))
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

fn find_id(grid: &Vec<Vec<u64>>, id: u64) -> Option<(i64, i64)> {
    grid.iter()
        .enumerate()
        .find_map(|(i, row)| row.iter().position(|&x| x == id).map(|j| (i, j)))
        .and_then(|(a, b)| Some((a as i64, b as i64)))
}

pub fn part_two(input: &str) -> Option<u64> {
    let links = parse_links(input);
    let (mut edges, mut corners) = (IntSet::<u64>::default(), IntSet::<u64>::default());
    for (k, v) in &links {
        match v.len() {
            3 => edges.insert(*k),
            2 => corners.insert(*k),
            _ => false,
        };
    }

    let mut current_node = corners.iter().next().unwrap();
    let mut top_edge: Vec<u64> = vec![];
    loop {
        let current_links = links.get(current_node).unwrap();
        if let Some(next_edge) = current_links
            .iter()
            .find(|x| edges.contains(x) && !(top_edge.last() == Some(*x)))
        {
            top_edge.push(*current_node);
            current_node = next_edge;
        } else if let Some(next_corner) = current_links
            .iter()
            .find(|x| corners.contains(x) && !(top_edge.last() == Some(*x)))
        {
            top_edge.push(*current_node);
            top_edge.push(*next_corner);
            break;
        }
    }

    let width = top_edge.len();
    let height = links.len() / width;
    let mut grid = vec![vec![0u64; width]; height];
    grid[0].copy_from_slice(&top_edge);

    // Fill in the leading edge first since that's special
    grid[1][0] = *links
        .get(&grid[0][0])
        .unwrap()
        .iter()
        .find(|x| *x != &grid[0][1])
        .unwrap();
    for i in 2..height {
        let candidates = links.get(&grid[i - 1][0]).unwrap();
        grid[i][0] = *candidates
            .iter()
            .find(|x| (**x != grid[i - 2][0]) && (edges.contains(*x) || corners.contains(*x)))
            .unwrap();
    }

    // Now we place in the fully connected values
    for i in 1..height {
        for j in 1..width {
            let a = links.get(&grid[i - 1][j]).unwrap();
            let b = links.get(&grid[i][j - 1]).unwrap();
            grid[i][j] = *a
                .intersection(b)
                .find(|x| **x != grid[i - 1][j - 1])
                .unwrap();
        }
    }

    // search for the preordained ids
    // * The light with ID `1` goes at coordinates `47,30`.
    // * The light with ID `2` goes at coordinates `29,59`.
    // * The light with ID `3` goes at coordinates `56,35`.

    let pos_1 = find_id(&grid, 1).expect("Can't find id 1");
    let pos_2 = find_id(&grid, 2).expect("Can't find id 2");
    let pos_3 = find_id(&grid, 3).expect("Can't find id 3");

    let diff_12 = (pos_2.0 - pos_1.0, pos_2.1 - pos_1.1);
    let diff_13 = (pos_3.0 - pos_1.0, pos_3.1 - pos_1.1);
    let goal_12: (i64, i64) = (29 - 47, 59 - 30);
    let goal_13: (i64, i64) = (56 - 47, 35 - 30);
    // let goal_12: (i64, i64) = (10 - 11, 22 - 20);
    // let goal_13: (i64, i64) = (12 - 11, 20 - 20);

    type M = [[i64; 2]; 2];

    #[rustfmt::skip]
    const CANDIDATES: [M; 8] = [
        [[ 1, 0], [ 0, 1]],  // identity
        [[ 0,-1], [ 1, 0]],  // rot 90
        [[-1, 0], [ 0,-1]],  // rot 180
        [[ 0, 1], [-1, 0]],  // rot 270
        [[ 1, 0], [ 0,-1]],  // flip y
        [[-1, 0], [ 0, 1]],  // flip x
        [[ 0, 1], [ 1, 0]],  // flip on y = x
        [[ 0,-1], [-1, 0]],  // flip on y = -x
    ];

    fn apply(m: &M, (x, y): (i64, i64)) -> (i64, i64) {
        (m[0][0] * x + m[0][1] * y, m[1][0] * x + m[1][1] * y)
    }

    let m = CANDIDATES
        .iter()
        .find(|m| apply(m, diff_12) == goal_12 && apply(m, diff_13) == goal_13)
        .expect("No M matches");

    let v_m = apply(m, pos_1);

    // let t = (11 - v_m.0, 20 - v_m.1);
    // let pos_7 = find_id(&grid, 7).expect("Can't find id 7");
    // let (a, b) = apply(m, pos_7);
    // let answer = (a + t.0, b + t.1);

    let t = (47 - v_m.0, 30 - v_m.1);
    let pos_2026 = find_id(&grid, 2026).expect("Can't find id 2026");
    let (a, b) = apply(m, pos_2026);
    let answer = (a + t.0, b + t.1);

    // println!("{m:?}");

    Some((answer.0 * 1_000_000 + answer.1) as u64)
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
        assert_eq!(result, Some(12000022));
    }
}
