use std::{collections::HashMap, env, error, fs};

fn solve(input: String) -> Result<(i64, i64), Box<dyn error::Error>> {
    let mut ids: Vec<i64> = input
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect();

    let mut counts = HashMap::new();
    for &id in &ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    ids.sort_by(|a, b| {
        counts[b].cmp(&counts[a]).then_with(|| a.cmp(b))
    });
    ids.dedup();

    let part_1 = ids[0..3].iter().product();
    let part_2 = ids[ids.len() - 3..].iter().product();

    Ok((part_1, part_2))
}

fn main() -> Result<(), Box<dyn error::Error>> {
    let path = env::args().nth(1).ok_or("Missing path argument")?;
    let file_content = fs::read_to_string(path)?;
    let (part_1, part_2) = solve(file_content)?;
    println!("Part 1: {part_1}\nPart 2: {part_2}");
    Ok(())
}