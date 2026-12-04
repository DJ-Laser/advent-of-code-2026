advent_of_code::solution!(4);

fn min_barcode(barcode: &[Option<u8>]) -> u64 {
    for instruction_len in 1..barcode.len() {
        let valid = (0..instruction_len)
            .flat_map(|start| {
                let mut i = start;
                // Instruction has this color this position
                let mut first_color = None;

                loop {
                    if let Some(color) = barcode.get(i) {
                        if let Some(&first_color) = first_color {
                            // If the color is different, this instruction length is not valid for this barcode
                            if color.is_some_and(|color| color != first_color) {
                                break Some(());
                            }
                        } else if let Some(color) = color {
                            // Set first non ? barcode color to the expected pattern color
                            first_color = Some(color)
                        }
                    } else {
                        break None;
                    }

                    i += instruction_len;
                }
            })
            .next()
            .is_none();

        if valid {
            return instruction_len as u64;
        }
    }

    barcode.len() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut barcodes: Vec<Vec<Option<u8>>> = Vec::new();

    for line in input.trim().lines() {
        let mut barcode = Vec::new();

        for c in line.chars() {
            let color = match c {
                '?' => None,
                'r' => Some(0),
                'o' => Some(1),
                'y' => Some(2),
                'g' => Some(3),
                'b' => Some(4),
                'v' => Some(5),
                _ => return None,
            };

            barcode.push(color);
        }

        barcodes.push(barcode);
    }

    let mut total = 0;

    for barcode in barcodes {
        total += min_barcode(&barcode)
    }

    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut barcode: Vec<Option<u8>> = Vec::new();

    for line in input.trim().lines() {
        for c in line.chars() {
            let color = match c {
                '?' => None,
                'r' => Some(0),
                'o' => Some(1),
                'y' => Some(2),
                'g' => Some(3),
                'b' => Some(4),
                'v' => Some(5),
                _ => return None,
            };

            barcode.push(color);
        }
    }

    Some(min_barcode(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
