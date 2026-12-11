use std::{env, error::Error, fs, sync::LazyLock};

use regex::Regex;

#[derive(Debug)]
enum Op {
    Add(i64),
    Sub(i64)
}

#[derive(Debug)]
enum Condition {
    Gt(i64),
    Lt(i64)
}

#[derive(Debug)]
struct Instruction {
    operation: Op,
    condition: Option<Condition>
}

static RE_INSTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"acc = (acc|-?\d*) (\+|-) (acc|-?\d*)(?: if acc ([<>]) (-?\d*))?").unwrap());

fn solve (input: &str) -> (i64, i64) {
    let mut instructions = parse_instructions(input);

    let part_1 = execute_instructions(&instructions, 2026);
    println!("{}", execute_instructions(&instructions, 419));

    let (left_bound, right_bound) = get_ranges(&mut instructions, (2026, 2026));


    (part_1, left_bound)
}

fn parse_instructions(input: &str) -> Vec<Instruction> {
    let instructions: Vec<Instruction> = input
        .lines()
        .map(|line| {
            let caps = RE_INSTR.captures(line).unwrap();
            let operation = match &caps[2] {
                "+" => Some(Op::Add(caps[3].parse().unwrap())),
                "-" => Some(Op::Sub(caps[1].parse().unwrap())),
                _ => None
            };
            let condition = caps.get(4).and_then(|cap| match cap.as_str() {
                ">" => Some(Condition::Gt(caps[5].parse().unwrap())),
                "<" => Some(Condition::Lt(caps[5].parse().unwrap())),
                _ => None,
            });
            Instruction { operation: operation.unwrap(), condition }
        })
        .collect();

    instructions
}

fn get_ranges(instructions: &[Instruction], target_range: (i64, i64)) -> (i64, i64) {
    let Some(instruction) = instructions.last() else {
        return target_range;
    };

    let Some(condition) = &instruction.condition else {
        let next_range = match instruction.operation {
            Op::Add(val) => (target_range.0 - val, target_range.1 - val),
            Op::Sub(val) => (val - target_range.0, val - target_range.1),
        };
        return get_ranges(&instructions[0..instructions.len() - 1], next_range);
    };

    target_range
}

fn execute_instructions(instructions: &Vec<Instruction>, initial_acc: i64) -> i64 {
    instructions
        .into_iter()
        .fold(initial_acc, |acc, instr| {
            if let Some(condition) = &instr.condition {
                match condition {
                    Condition::Gt(val) if acc <= *val => return acc,
                    Condition::Lt(val) if acc >= *val => return acc,
                    _ => {}
                }
            }

            match instr.operation {
                Op::Add(val) => acc + val,
                Op::Sub(val) => val - acc,
            }
        })
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or("Missing path argument")?;
    let file_content = fs::read_to_string(path)?;
    let (part_1, part_2) = solve(&file_content);
    println!("Part 1: {part_1}\nPart 2: {part_2}");
    Ok(())
}