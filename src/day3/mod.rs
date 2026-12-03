#![allow(unused)]

// Problem statement: https://adventofcode.com/2026/day/3

use std::collections::HashSet;

/// Counts grid-aligned squares whose four corners contain trees (`#`).
pub fn foggy_forest_part_one(input: &str) -> i64 {
    let map: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let mut count = 0;

    for (top, row) in map.iter().enumerate() {
        for left in 0..row.len() {
            let max_side = (map.len() - top - 1).min(row.len() - left - 1);

            for side in 1..=max_side {
                let right = left + side;
                let bottom = top + side;

                if row[left] == b'#'
                    && row[right] == b'#'
                    && map[bottom].get(left) == Some(&b'#')
                    && map[bottom].get(right) == Some(&b'#')
                {
                    count += 1;
                }
            }
        }
    }

    count
}

/// Counts squares of any orientation whose four corners contain trees (`#`).
pub fn foggy_forest_part_two(input: &str) -> i64 {
    let trees: Vec<(i32, i32)> = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.bytes()
                .enumerate()
                .filter(|&(_, cell)| cell == b'#')
                .map(move |(column, _)| (row as i32, column as i32))
        })
        .collect();
    let tree_positions: HashSet<(i32, i32)> = trees.iter().copied().collect();
    let mut squares: HashSet<[(i32, i32); 4]> = HashSet::new();

    for first in 0..trees.len() {
        for second in first + 1..trees.len() {
            let (row1, column1) = trees[first];
            let (row2, column2) = trees[second];
            let row_delta = row2 - row1;
            let column_delta = column2 - column1;

            for direction in [-1, 1] {
                let perpendicular_row = -column_delta * direction;
                let perpendicular_column = row_delta * direction;
                let third = (row2 + perpendicular_row, column2 + perpendicular_column);
                let fourth = (row1 + perpendicular_row, column1 + perpendicular_column);

                if tree_positions.contains(&third) && tree_positions.contains(&fourth) {
                    let mut corners = [trees[first], trees[second], third, fourth];
                    corners.sort_unstable();
                    squares.insert(corners);
                }
            }
        }
    }

    squares.len() as i64
}

#[cfg(test)]
mod tests {
    use super::{foggy_forest_part_one, foggy_forest_part_two};

    #[test]
    fn sample_maps_from_description() {
        let samples = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#", 1),
            (".....\n.....\n.....\n.##..\n.##..\n.....", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1),
            ("#..#\n.##.\n.##.\n#..#", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#", 2),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                2,
            ),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ];

        for (map, expected) in samples {
            assert_eq!(foggy_forest_part_one(map), expected, "map:\n{map}");
        }
    }

    #[test]
    fn rotated_square_samples_from_description() {
        let samples = [
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            (
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
                1,
            ),
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                6,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                6,
            ),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######",
                196,
            ),
        ];

        for (map, expected) in samples {
            assert_eq!(foggy_forest_part_two(map), expected, "map:\n{map}");
        }
    }
}
