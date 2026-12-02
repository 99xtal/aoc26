use std::{collections::HashMap, env, error, fs};

fn solve(input: &str) -> (i64, i64) {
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

    let part_1 = ids[..3].into_iter().product();
    let part_2 = ids[ids.len()-3..].into_iter().product();

    (part_1, part_2)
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

    const EXAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn day_1_part_1_example() {
        let (part_1, _) = solve(EXAMPLE);
        assert_eq!(part_1, 186276);
    }

    #[test]
    fn day_1_part_2_example() {
        let (_, part_2) = solve(EXAMPLE);
        assert_eq!(part_2, 193050);
    }
}