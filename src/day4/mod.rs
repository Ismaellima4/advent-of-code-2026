#![allow(unused)]

// Problem statement: https://adventofcode.com/2026/day/4

pub fn perilous_pier_part_one(input: &str) -> i64 {
    let mut total = 0;

    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let barcode = line.as_bytes();

        'periods: for period in 1..=barcode.len() {
            let mut instructions = vec![None; period];

            for (index, &color) in barcode.iter().enumerate() {
                if color == b'?' {
                    continue;
                }

                let instruction = &mut instructions[index % period];
                match instruction {
                    Some(existing) if *existing != color => continue 'periods,
                    Some(_) => {}
                    None => *instruction = Some(color),
                }
            }

            total += period as i64;
            break;
        }
    }

    total
}

pub fn perilous_pier_part_two(input: &str) -> i64 {
    let input: String = input.trim().chars().filter(|c| c != &'\n').collect();
    perilous_pier_part_one(&input)
}

#[cfg(test)]
mod tests {
    use super::{perilous_pier_part_one, perilous_pier_part_two};

    const SAMPLE: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
    const GIANT_BARCODE_SAMPLE: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";

    #[test]
    fn sample_from_description() {
        assert_eq!(perilous_pier_part_one(SAMPLE), 16);
    }

    #[test]
    fn giant_barcode_sample_from_description() {
        assert_eq!(perilous_pier_part_two(GIANT_BARCODE_SAMPLE), 16);
    }
}
