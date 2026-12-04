use nohash_hasher::IntSet;

advent_of_code::solution!(4);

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

fn check_barcode(barcode: &Vec<Option<usize>>) -> usize {
    // For each possible length of instructions
    'step_loop: for step in 1..barcode.len() {
        // We collect each Nth character into a set
        // if any set has > 1 element, there's a collision
        // if there's no collisions, this step works
        let mut chunks = barcode
            .chunks(step)
            .map(|chunk| chunk.iter())
            .collect::<Vec<_>>();
        // Iterate through all chunks at once
        // checking for collisions for the chunks' nth values
        for _i in 0..(chunks.get(0).unwrap().len()) {
            let mut collisions: IntSet<usize> = Default::default();
            let collided = chunks
                .iter_mut()
                .filter_map(|chunk| chunk.next().and_then(|v| *v))
                .any(|value| collisions.insert(value) && collisions.len() > 1);
            if collided {
                continue 'step_loop; // This step can't work, back out
            }
        }
        // println!("Step [{step}] has no collisions!");
        return step;
    }
    // no shorter step size was found
    return barcode.len();
}

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes = input
        .lines()
        .map(|line| line.trim().chars().map(|c| to_int(c)).collect::<Vec<_>>());

    let total_instructions = barcodes
        .map(|barcode| check_barcode(&barcode))
        .sum::<usize>();

    Some(total_instructions as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let long_barcode = input
        .replace("\n", "")
        .chars()
        .map(|c| to_int(c))
        .collect::<Vec<_>>();
    Some(check_barcode(&long_barcode) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two() {
        let result =
            part_two("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r");
        assert_eq!(result, Some(16));
    }
}
