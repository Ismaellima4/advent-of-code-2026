mod day1;
mod day2;
mod day3;
mod day4;

fn main() -> std::io::Result<()> {
    // day 1
    let input = read_input("src/day1/input.txt")?;
    println!(
        "day 1 =>  part 1: {}, part 2: {}",
        day1::dusty_shed_part_one(&input),
        day1::dusty_shed_part_two(&input)
    );

    //day 2
    let input = read_input("src/day2/input.txt")?;
    println!(
        "day 2 =>  part 1: {}, part 2: {}",
        day2::fulminating_farmland_part_one(&input),
        day2::fulminating_farmland_part_two(&input)
    );

    //day 3
    let input = read_input("src/day3/input.txt")?;
    println!(
        "day 3 =>  part 1: {}, part 2: {}",
        day3::foggy_forest_part_one(&input),
        day3::foggy_forest_part_two(&input)
    );

    //day 3
    let input = read_input("src/day4/input.txt")?;
    println!(
        "day 4 =>  part 1: {}, part 2: {}",
        day4::perilous_pier_part_one(&input),
        day4::perilous_pier_part_two(&input)
    );

    Ok(())
}

fn read_input(input: &str) -> std::io::Result<String> {
    std::fs::read_to_string(input)
}
