use std::{collections::HashSet, env, error::Error, fs, sync::LazyLock};

use regex::Regex;

use crate::Instruction::{Append, Backspace, Divide, Multiply, Replace};

#[derive(Debug)]
enum Instruction {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

static RE_APPEND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[(\d+)\]$").unwrap());
static RE_MULT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\*(\d+)\]$").unwrap());
static RE_DIV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\/(\d+)\]$").unwrap());
static RE_REPLACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[(\d+)->(\d+)\]$").unwrap());

fn parse_instruction(inst_str: &str) -> Option<Instruction> {
    if inst_str == "[bksp]" {
        return Some(Instruction::Backspace);
    } else if inst_str == "[oct]" {
        return Some(Instruction::Octal);
    } else if let Some(caps) = RE_APPEND.captures(inst_str) {
        return Some(Instruction::Append(caps[1].parse().ok()?));
    } else if let Some(caps) = RE_MULT.captures(inst_str) {
        return Some(Instruction::Multiply(caps[1].parse().ok()?));
    } else if let Some(caps) = RE_DIV.captures(inst_str) {
        return Some(Instruction::Divide(caps[1].parse().ok()?));
    } else if let Some(caps) = RE_REPLACE.captures(inst_str) {
        return Some(Instruction::Replace(
            caps[1].parse().ok()?,
            caps[2].parse().ok()?,
        ));
    } else {
        return None;
    }
}

fn execute_instruction(instr: &Instruction, operand: i32) -> Result<i32, std::num::ParseIntError> {
    match instr {
        Append(val) => Ok((operand * 10) + val),
        Multiply(val) => Ok(operand * val),
        Divide(val) => Ok(operand / val),
        Backspace => Ok(operand / 10),
        Instruction::Octal => format!("{:o}", operand).parse(),
        Replace(from, to) => operand
            .to_string()
            .replace(&from.to_string(), &to.to_string())
            .parse(),
    }
}

fn solve(input: &str) -> (i64, i64) {
    let instructions: Vec<Instruction> =
        input.split(" ").map(parse_instruction).flatten().collect();

    let mut combinations = Vec::new();

    for i in 0..instructions.len() {
        combinations.push(vec![&instructions[i]]);

        for j in 0..instructions.len() {
            combinations.push(vec![&instructions[i], &instructions[j]]);

            for k in 0..instructions.len() {
                combinations.push(vec![&instructions[i], &instructions[j], &instructions[k]]);
            }
        }
    }

    let mut results: HashSet<i32> = HashSet::new();

    for combination in combinations {
        let mut working_result = 0;

        for instruction in combination {
            working_result = match execute_instruction(instruction, working_result) {
                Ok(r) => r,
                Err(_) => panic!("something bad happened"),
            }
        }

        results.insert(working_result);
    }

    let sum: i32 = results.iter().sum();

    // recursive stuff

    (sum as i64, 0)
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
    fn instruction_examples() {
        assert_eq!(execute_instruction(&Instruction::Append(3), 0).unwrap(), 3);
        assert_eq!(
            execute_instruction(&Instruction::Multiply(11), 123).unwrap(),
            1353
        );
        assert_eq!(execute_instruction(&Instruction::Divide(7), 16).unwrap(), 2);
        assert_eq!(
            execute_instruction(&Instruction::Replace(1, 8), 101).unwrap(),
            808
        );
        assert_eq!(execute_instruction(&Instruction::Octal, 123).unwrap(), 173);
        assert_eq!(execute_instruction(&Instruction::Backspace, 2).unwrap(), 0);
        assert_eq!(execute_instruction(&Instruction::Backspace, 0).unwrap(), 0);
    }

    #[test]
    fn part_1_example() {
        let (part_1, _) = solve("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(part_1, 4268);
    }
}
