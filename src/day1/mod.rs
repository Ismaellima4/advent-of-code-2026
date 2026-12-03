#![allow(unused)]

// Problem statement: https://adventofcode.com/2026/day/1

use std::collections::BTreeMap;

pub fn dusty_shed_part_one(input: &str) -> i64 {
    let mut items = count_ids(input);
    items.sort_by_key(|a| std::cmp::Reverse(a.1));
    items
        .into_iter()
        .take(3)
        .map(|(id, _)| i64::from(id))
        .product()
}

pub fn dusty_shed_part_two(input: &str) -> i64 {
    let mut items = count_ids(input);
    items.sort_by_key(|a| a.1);
    items
        .into_iter()
        .take(3)
        .map(|(id, _)| i64::from(id))
        .product()
}

fn count_ids(input: &str) -> Vec<(i32, i32)> {
    let mut entries: BTreeMap<i32, i32> = BTreeMap::new();

    input.lines().for_each(|line| {
        let id = line.trim().parse::<i32>().unwrap();
        *entries.entry(id).or_insert(0) += 1;
    });

    entries.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::{dusty_shed_part_one, dusty_shed_part_two};

    const SAMPLE: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn sample_from_description_part_one() {
        assert_eq!(dusty_shed_part_one(SAMPLE), 186276);
    }

    #[test]
    fn sample_from_description_part_two() {
        assert_eq!(dusty_shed_part_two(SAMPLE), 193050);
    }
}
