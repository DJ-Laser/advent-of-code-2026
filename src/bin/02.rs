advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let mut waypoint: u64 = 0;
    let mut distance: u64 = 0;

    for c in input.trim().chars() {
        let next: u64 = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => return None,
        };

        distance += if next <= waypoint {
            next + 6 - waypoint
        } else {
            next - waypoint
        };

        waypoint = next
    }

    Some(distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    let stops: u64 = input.trim().chars().count() as u64;

    Some(stops * 6 - 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(23));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(103));
    }
}
