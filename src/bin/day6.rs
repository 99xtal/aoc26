use std::{collections::{HashMap, HashSet}, env, error, fs, sync::LazyLock};

use regex::Regex;

static RE_DIGITS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());

fn build_adjacency_list(problem_input: &str) -> HashMap<&str, HashSet<&str>> {
    let nodes: Vec<(&str, HashSet<&str>)> = problem_input
        .lines()
        .map(|line| {
            let mut matches = RE_DIGITS.find_iter(line).map(|m| m.as_str());
            let node: &str = matches.next().unwrap();
            let neighbors: HashSet<&str> = matches.collect();
            return (node, neighbors);
        })
        .collect();

    let mut adj_list: HashMap<&str, HashSet<&str>> = HashMap::new();
    for (node, neighbors) in nodes {
        for &n in &neighbors {
            adj_list.entry(n).or_default().insert(node);
        }

        adj_list.entry(node).or_default().extend(neighbors);
    }
    
    adj_list
}

fn solve(input: &str) -> (i64, i64) {
    let adj_list = build_adjacency_list(input);

    let start_corner = *adj_list.iter().find(|(_, neighbors)| neighbors.len() == 2).unwrap().0;

    let mut first_row = vec![start_corner];
    let mut used = HashSet::from([start_corner]);
    loop {
        let cur = *first_row.last().unwrap();
        let next = adj_list[cur]
            .iter()
            .find(|&&n| !used.contains(n) && adj_list[n].len() < 4)
            .unwrap();
        first_row.push(next);
        used.insert(next);
        if adj_list[next].len() == 2 {
            break;
        }
    }

    let mut grid = vec!(first_row);
    while adj_list.len() > used.len() {
        let next_row: Vec<&str> = grid
            .last()
            .unwrap()
            .iter()
            .map(|&n| *adj_list[n].iter().find(|&&node| !used.contains(node)).unwrap())
            .collect();
        used.extend(&next_row);
        grid.push(next_row);
    }

    let grid_size = grid[0].len();
    let middle_point = grid[grid_size / 2][grid_size / 2].parse().unwrap();
 
    (middle_point, 0)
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