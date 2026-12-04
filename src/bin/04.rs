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

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes = input
        .lines()
        .map(|line| line.trim().chars().map(|c| to_int(c)).collect::<Vec<_>>());

    let mut instructions: u64 = 0;
    'barcode_loop: for barcode in barcodes {
        'step_loop: for step in 1..barcode.len() {
            // We collect each Nth character into a set
            // if any set has > 1 element, there's a collision
            // if there's no collisions, this step works
            let mut chunks = barcode
                .chunks(step)
                .map(|chunk| chunk.iter())
                .collect::<Vec<_>>();
            for i in 0..(chunks.get(0)?.len()) {
                let slot = chunks
                    .iter_mut()
                    .filter_map(|chunk| chunk.next().and_then(|v| *v))
                    .collect::<IntSet<_>>();
                if slot.len() > 1 {
                    // print!("Step {step} can't work due to collision in phase {i}:");
                    // println!("\tCollisions: {slot:?}");
                    continue 'step_loop;
                }
            }
            // println!("Step [{step}] has no collisions!");
            instructions += step as u64;
            continue 'barcode_loop;
        }
        let barcode_length = barcode.len();
        // println!("No pattern, adding the full length [{barcode_length}]");
        instructions += barcode_length as u64;
    }

    Some(instructions)
}

pub fn part_two(input: &str) -> Option<u64> {
    let long_barcode = input.replace("\n", "");
    part_one(&long_barcode)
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
