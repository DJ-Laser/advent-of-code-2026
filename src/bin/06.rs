use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(6);

pub fn parse_input(input: &str) -> HashMap<u64, Vec<u64>> {
    let mut manual = HashMap::new();

    for line in input.split_ascii_whitespace() {
        let mut split = line.split('-');
        let id: u64 = split.next().unwrap().parse().unwrap();
        let mut connections = Vec::new();

        for connected_to in split.next().unwrap().split(',') {
            connections.push(connected_to.parse().unwrap());
        }

        manual.insert(id, connections);
    }

    manual
}

pub fn id_tuple(a: u64, b: u64) -> (u64, u64) {
    if a > b { (a, b) } else { (b, a) }
}

pub fn distances_to(start_id: u64, connections: &HashMap<u64, HashSet<u64>>) -> HashMap<u64, i32> {
    let mut distances: HashMap<u64, i32> = HashMap::from([(start_id, 0)]);
    let mut queue = VecDeque::new();
    queue.push_back(start_id);

    while let Some(id) = queue.pop_front() {
        for &connected_to in connections.get(&id).unwrap().iter() {
            if !distances.contains_key(&connected_to) {
                distances.insert(connected_to, distances.get(&id).copied().unwrap() + 1);
                queue.push_back(connected_to);
            }
        }
    }

    distances
}

pub fn part_one(input: &str) -> Option<u64> {
    let manual = parse_input(input);
    let mut all_connections: HashMap<u64, HashSet<u64>> = HashMap::new();

    for (&id, connections) in manual.iter() {
        for &connected in connections {
            all_connections.entry(id).or_default().insert(connected);
            all_connections.entry(connected).or_default().insert(id);
        }
    }

    let mut distances: HashMap<u64, u64> = HashMap::new();

    for &id in all_connections.keys() {
        distances.insert(
            id,
            distances_to(id, &all_connections)
                .values()
                .map(|v| *v as u64)
                .sum(),
        );
    }

    distances
        .into_iter()
        .min_by_key(|(_, v)| *v)
        .map(|(k, _)| k)
}

fn manhattan_distance((x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> i32 {
    (x1 - x2).abs() + (y1 - y2).abs()
}

fn get_step_pos(
    x: i32,
    y: i32,
    xs: &[i32],
    ys: &[i32],
    distances_to: impl Iterator<Item = i32> + Clone,
) -> Option<(i32, i32)> {
    const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let mut out = None;

    for (dx, dy) in DIRS {
        let new_x = x + dx;
        let new_y = y + dy;

        let all_match = xs
            .iter()
            .copied()
            .zip(ys.iter().copied())
            .zip(distances_to.clone())
            .all(|(p, to_p)| manhattan_distance((new_x, new_y), p) == to_p);

        if all_match {
            if out.is_some() {
                // ambigous direction
                return None;
            }

            out = Some((new_x, new_y));
        }
    }

    out
}

pub fn part_two(input: &str) -> Option<u64> {
    let manual = parse_input(input);
    let mut all_connections: HashMap<u64, HashSet<u64>> = HashMap::new();

    for (&id, connections) in manual.iter() {
        for &connected in connections {
            all_connections.entry(id).or_default().insert(connected);
            all_connections.entry(connected).or_default().insert(id);
        }
    }

    let distances_to_target = distances_to(2026, &all_connections);

    let xs = vec![47, 29, 56, 36];
    let ys = vec![30, 59, 35, 59];
    let distances_to = [
        distances_to(1, &all_connections),
        distances_to(2, &all_connections),
        distances_to(3, &all_connections),
        distances_to(735, &all_connections),
    ];

    let target_fn = |id, _| *distances_to_target.get(&id).unwrap();

    let mut queue = VecDeque::new();
    queue.push_back((1, xs[0], ys[0]));
    let mut seen_target_distances = HashMap::new();
    let mut seen_positions = HashMap::new();

    while let Some((id, x, y)) = queue.pop_front() {
        let target_dist = target_fn(id, (x, y));

        println!();
        println!("parent ({x}, {y}) target dist: {target_dist}");
        println!();

        if target_dist == 0 {
            println!("found: id {id} at ({x}, {y})");
            println!(
                "distance to 2026: {}",
                *distances_to_target.get(&id).unwrap()
            );
            break;
        }

        for &connected in all_connections.get(&id).unwrap() {
            let Some((new_x, new_y)) = get_step_pos(
                x,
                y,
                &xs,
                &ys,
                distances_to.iter().map(|d| *d.get(&connected).unwrap()),
            ) else {
                continue;
            };

            if seen_target_distances.contains_key(&connected) {
                if *seen_positions.get(&connected).unwrap() != (new_x, new_y) {
                    panic!("different position for same id")
                }

                continue;
            }

            let new_target_dist = target_fn(connected, (new_x, new_y));
            println!(
                "candidate id {connected} ({new_x}, {new_y}) dist: {}",
                new_target_dist
            );

            if new_target_dist < target_dist {
                queue.push_front((connected, new_x, new_y));
            } else {
                queue.push_back((connected, new_x, new_y));
            }

            seen_target_distances.insert(connected, new_target_dist);
            seen_positions.insert(connected, (new_x, new_y));
        }
    }

    if let Some((id, dist)) = seen_target_distances.into_iter().min_by_key(|(_, v)| *v) {
        let (x, y) = *seen_positions.get(&id).unwrap();
        println!("Best id: {id} at ({x}, {y}) dist: {dist}");
    };

    // d1 = |x-x1| + |y-y1|
    // d2 = |x-x2| + |y-y2|
    // d3 = |x-x3| + |y-y3|

    // x = x1 ± (d1 - |y-y1|)
    // y = y2 ± (d2 - |x-x2|)
    // d3 = |x-x3| + |y-y3|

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
        assert_eq!(result, Some(7));
    }
}
