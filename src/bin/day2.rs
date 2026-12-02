use std::collections::HashMap;
use std::{env, fs, iter};
use std::error::Error;

fn count_steps(program: &str) -> i64 {
    let waypoints = b"roygbv";
    let mut steps = 0;

    for next_waypoint in program.bytes() {
        steps += 1;

        while waypoints[steps % waypoints.len()] != next_waypoint {
            steps += 1;
        }
    }

    steps as i64
}

fn rearrange_program(program: &str) -> String {
    let mut waypoint_count_by_color: HashMap<u8, usize> = HashMap::new();

    for color in program.bytes() {
        waypoint_count_by_color.entry(color)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    const WAYPOINTS_IN_REVERSE: &[u8; 6] = b"rvbgyo";
    let mut rearranged_program = String::new();

    for &color in WAYPOINTS_IN_REVERSE {
        let n = *waypoint_count_by_color.get(&color).unwrap_or(&0);
        rearranged_program.extend(iter::repeat(color as char).take(n))
    }

    rearranged_program
}

fn solve(input: &str) -> (i64, i64) {
    let part_1 = count_steps(input);

    let rearranged = rearrange_program(input);
    let part_2 = count_steps(&rearranged);

    (part_1, part_2)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or("Missing path argument")?;
    let file_content = fs::read_to_string(path)?;
    let (part_1, part_2) = solve(&file_content);
    println!("Part 1: {part_1}\nPart 2: {part_2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_2_part_1_example_1() {
        let (part_1, _) = solve("obbvb");
        assert_eq!(part_1, 16);
    }

    #[test]
    fn day_2_part_1_example_2() {
        let (part_1, _) = solve("roygbv");
        assert_eq!(part_1, 11);
    }

    #[test]
    fn day_2_part_1_example_3() {
        let (part_1, _) = solve("vbgyor");
        assert_eq!(part_1, 30);
    }

    #[test]
    fn day_2_part_1_example_4() {
        let (part_1, _) = solve("vvvvvv");
        assert_eq!(part_1, 35);
    }

    #[test]
    fn day_2_part_2_example_1() {
        let (_, part_2) = solve("rybryb");
        assert_eq!(part_2, 32);
    }}