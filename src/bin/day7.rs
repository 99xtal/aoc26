use std::{collections::HashMap, env, error, fs, sync::LazyLock};

use regex::Regex;

#[derive(Debug)]
enum InstructionType {
    Position(i32, i32),
    Distance(String, i32, i32),
    Between(String, String)
}

static RE_POSITION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z]*) is at (-?\d*),(-?\d*)").unwrap());
static RE_BETWEEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Z]*) is between ([A-Z]*) and ([A-Z]*)").unwrap());
static RE_DISTANCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([A-Z]+) is ([+-]?\d+),([+-]?\d+) from ([A-Z]+)").unwrap());

fn eval(id: &str, instructions: &HashMap<&str, InstructionType>) -> Option<(i32, i32)> {
    println!("Evaluating {id}");

    let Some(instruction) = instructions.get(id) else {
        println!("Missing id: {id}");
        return None;
    };

    let value = match instruction {
        InstructionType::Position(x, y) => (*x, *y),
        InstructionType::Distance(id, x, y) => {
            let (dx, dy) = eval(id, instructions)?;
            (x + dx, y + dy)
        },
        InstructionType::Between(n1, n2) => {
            let p1 = eval(n1, instructions)?;
            let p2 = eval(n2, instructions)?;
            ((p2.0 + p1.0) / 2, (p2.1 + p1.1) / 2)
        }
    };

    Some(value)
}

fn parse_instructions(instr_list: &str) -> HashMap<&str, InstructionType> {
    let instructions: HashMap<&str, InstructionType> = instr_list
        .lines()
        .map(|line| {
            if let Some(caps) = RE_POSITION.captures(line) {
                return Some((caps.get(1).unwrap().as_str(), InstructionType::Position(caps[2].parse().unwrap(), caps[3].parse().unwrap())))
            } else if let Some(caps) = RE_BETWEEN.captures(line) {
                return Some((caps.get(1).unwrap().as_str(), InstructionType::Between(String::from(caps.get(2).unwrap().as_str()), String::from(caps.get(3).unwrap().as_str()))))
            } else if let Some(caps) = RE_DISTANCE.captures(line) {
                return Some((caps.get(1).unwrap().as_str(), InstructionType::Distance(String::from(caps.get(4).unwrap().as_str()), caps[2].parse().unwrap(), caps[3].parse().unwrap())))
            } else {
                return None
            }
        })
        .flatten()
        .collect();

    return instructions;
}

fn solve(input: &str) -> (String, String) {
    let instructions = parse_instructions(input);

    println!("{:?}", instructions);

    let part_1 = eval("SHOVEL", &instructions).unwrap();
    let part_2 = eval("X", &instructions).unwrap();

    (format!("{},{}", part_1.0, part_1.1), format!("{},{}", part_2.0, part_2.1))
}

fn main() -> Result<(), Box<dyn error::Error>> {
    let path = env::args().nth(1).ok_or("Missing path argument")?;
    let file_content = fs::read_to_string(path)?;
    let (part_1, part_2) = solve(file_content.as_str());
    println!("Part 1: {part_1}\nPart 2: {part_2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_1_part_1_example() {

    }

    #[test]
    fn day_1_part_2_example() {
    }
}