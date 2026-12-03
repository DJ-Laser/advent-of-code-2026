advent_of_code::solution!(3);

pub fn solve(input: &str, rotated: bool) -> Option<u64> {
    let mut grid: Vec<Vec<bool>> = Vec::new();

    for line in input.trim().split_ascii_whitespace() {
        let mut row = Vec::new();

        for c in line.chars() {
            row.push(match c {
                '.' => false,
                '#' => true,
                _ => return None,
            });
        }

        grid.push(row);
    }

    let width = grid.first()?.len();
    let height = grid.len();

    let has_tree = |x: usize, y: usize| grid.get(y).and_then(|row| row.get(x)).copied();

    let mut count = 0;

    for (x1, x2) in (0..width).flat_map(|x1| ((x1 + 1)..width).map(move |x2| (x1, x2))) {
        let size = x2 - x1;

        for y1 in 0..(height - size) {
            let y2 = y1 + size;

            for offset in 0..({ if rotated { size } else { 1 } }) {
                if has_tree(x1 + offset, y1)?
                    && has_tree(x2, y1 + offset)?
                    && has_tree(x2 - offset, y2)?
                    && has_tree(x1, y2 - offset)?
                {
                    count += 1;
                }
            }
        }
    }

    Some(count)
}

pub fn part_one(input: &str) -> Option<u64> {
    solve(input, false)
}

pub fn part_two(input: &str) -> Option<u64> {
    solve(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result: Option<u64> = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }
}
