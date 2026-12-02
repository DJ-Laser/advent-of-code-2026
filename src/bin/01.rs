use std::{cmp::Reverse, collections::HashMap};

advent_of_code::solution!(1);

fn solve(input: &str, sort_reverse: bool) -> Option<u64> {
    let mut ids: HashMap<u64, u64> = HashMap::new();

    for id in input.split_ascii_whitespace() {
        *ids.entry(id.parse().ok()?).or_default() += 1;
    }

    let mut id_pairs: Vec<_> = ids.into_iter().collect();
    if sort_reverse {
        id_pairs.sort_by_key(|(_, count)| Reverse(*count));
    } else {
        id_pairs.sort_by_key(|(_, count)| *count);
    }

    id_pairs
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .reduce(|a, b| a * b)
}

pub fn part_one(input: &str) -> Option<u64> {
    solve(input, true)
}

pub fn part_two(input: &str) -> Option<u64> {
    solve(input, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
