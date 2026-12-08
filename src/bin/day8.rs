use std::{env, error, fs};

fn generate_password_better(seed: &str, start: usize, length: usize) -> String {
    let mut password = String::new();
    
    for i in start-1..start + length - 1 {
        let c = char_at(i, seed).unwrap();
        password.push(c);
    }

    password
}

fn char_at(i: usize, seed: &str) -> Option<char> {
    if i < seed.len() {
        return seed.chars().nth(i);
    }

    let (cpos, cg) = get_pos_and_copy_group(i, seed);
    return char_at(cg + cpos - 1, seed);
}

fn get_pos_and_copy_group(i: usize, seed: &str) -> (usize, usize) {
    let Some(m) = i.checked_sub(seed.len()) else {
        return (0, 0);
    };
    let k = ((8 * m + 1).isqrt() - 1) / 2 + 1;
    let pos = m - k * (k - 1) / 2;
    (k - pos - 1, k)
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
    fn day_8_part_1_example() {
        let (part_1, _) = solve("Seed: abcde
password start: 60
password length: 8").unwrap();
        assert_eq!(part_1, "dceacbed");
    }
}