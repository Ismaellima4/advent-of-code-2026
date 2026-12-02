#![allow(unused)]

// Problem statement: https://adventofcode.com/2026/day/2

use std::{collections::HashMap, ops::Add};

pub fn fulminating_farmland_part_one(input: &str) -> i64 {
    // obbvb
    let mut sum = 0;
    let mut stop_index = 0;
    let waypoints = Vec::from(['r', 'o', 'y', 'g', 'b', 'v']);

    for target in input.trim().chars() {
        loop {
            stop_index = (stop_index + 1) % waypoints.len();
            sum += 1;

            if waypoints[stop_index] == target {
                break;
            }
        }
    }

    sum
}

pub fn fulminating_farmland_part_two(input: &str) -> i64 {
    let waypoints_priority = Vec::from(['r', 'v', 'b', 'g', 'y', 'o']);

    fulminating_farmland_part_one(&sort_with_vec(input, &waypoints_priority))
}

fn sort_with_vec(input: &str, priority: &[char]) -> String {
    let rank: HashMap<char, usize> = priority
        .iter()
        .enumerate()
        .map(|(idx, &ch)| (ch, idx))
        .collect();

    let mut chars: Vec<char> = input.chars().collect();

    chars.sort_by_key(|&ch| match rank.get(&ch) {
        Some(&idx) => (0, idx),
        None => (1, 0),
    });

    chars.into_iter().collect()
}

#[cfg(test)]
mod test {
    use std::vec;

    use crate::day2::{fulminating_farmland_part_one, fulminating_farmland_part_two};

    #[test]
    fn sample_from_description_part_one() {
        let inputs = vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        assert_eq!(inputs[0].1, fulminating_farmland_part_one(inputs[0].0));
        assert_eq!(inputs[1].1, fulminating_farmland_part_one(inputs[1].0));
        assert_eq!(inputs[2].1, fulminating_farmland_part_one(inputs[2].0));
        assert_eq!(inputs[3].1, fulminating_farmland_part_one(inputs[3].0));
    }

    #[test]
    fn sample_from_description_part_two() {
        let inputs = vec![
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        assert_eq!(inputs[0].1, fulminating_farmland_part_two(inputs[0].0));
        assert_eq!(inputs[1].1, fulminating_farmland_part_two(inputs[1].0));
        assert_eq!(inputs[2].1, fulminating_farmland_part_two(inputs[2].0));
    }
}
