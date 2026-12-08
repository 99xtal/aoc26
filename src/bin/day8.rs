use std::{env, error, fs};

fn generate_password_better(seed: &str, start: usize, length: usize) -> String {
    let mut password = String::new();
    
    for i in start-1..start + length - 1 {
        let c = char_at(i, seed);
        password.push(c);
    }

    password
}

fn char_at(mut i: usize, seed: &str) -> char {
    let seed = seed.as_bytes();
    while i >= seed.len() {
        i = get_source_index(i, seed.len());
    }
    
    return seed[i] as char;
}

fn get_source_index(i: usize, seed_len: usize) -> usize {
    let m = i - seed_len;
    let k = ((8 * m + 1).isqrt() - 1) / 2 + 1;
    let pos = m - k * (k - 1) / 2;
    2 * k - pos - 2
}

fn solve(input: &str) -> Result<(String, String), Box<dyn error::Error>> {
    let seed = input
        .lines()
        .nth(0)
        .ok_or("Missing seed line")?
        .strip_prefix("Seed: ")
        .ok_or("Malformed seed line")?
        .trim();

    let password_start: usize = input
        .lines()
        .nth(1)
        .ok_or("Missing password start line")?
        .strip_prefix("Password start: ")
        .ok_or("Malformed password start line")?
        .trim()
        .parse()?;

    let password_length: usize = input
        .lines()
        .nth(2)
        .ok_or("Missing password length line")?
        .strip_prefix("Password length: ")
        .ok_or("Malformed password length line")?
        .trim()
        .parse()?;

    let password = generate_password_better(seed, password_start, password_length);
    let crazy_password = generate_password_better(seed, password_start + 100000000000000, password_length);

    Ok((password, crazy_password))
}

fn main() -> Result<(), Box<dyn error::Error>> {
    let path = env::args().nth(1).ok_or("Missing path argument")?;
    let file_content = fs::read_to_string(path)?;
    let (part_1, part_2) = solve(file_content.as_str())?;
    println!("Part 1: {part_1}\nPart 2: {part_2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let (part_1, part_2) = solve("Seed: abcde
Password start: 60
Password length: 8").unwrap();
        assert_eq!(part_1, "dceacbed");
        assert_eq!(part_2, "edebcaac");
    }
}