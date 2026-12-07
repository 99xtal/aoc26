use std::{env, error::Error, fs};

fn has_n_length_repeating_substring(input: &str, n: usize) -> bool {
    let input_chars: Vec<char> = input.chars().collect();
    for i in 0..n {
        let mut test_char = input_chars[i];
        for j in (i..input.len()).step_by(n) {
            if test_char != '?' && input_chars[j] != '?' && test_char != input_chars[j] {
                return false;
            }
            if test_char == '?' {
                test_char = input_chars[j];
            }
        }
    }
    return true;
}

fn find_repeating_substring_len(input: &str) -> usize {
    for n in 1..input.len() {
        if has_n_length_repeating_substring(input, n) {
            return n;
        }
    }

    return input.len();
}

fn solve(input: &str) -> (i64, i64) {
    let mut part_1_count = 0;

    for line in input.lines() {
        part_1_count += find_repeating_substring_len(line);
    }

    let oneline = input.replace("\n", "");
    let part_2_count = find_repeating_substring_len(&oneline);
    (part_1_count as i64, part_2_count as i64)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or("Missing path argument")?;
    let file_content = fs::read_to_string(path)?;
    let (part_1, part_2) = solve(&file_content);
    println!("Part 1: {part_1}\nPart 2: {part_2}");
    Ok(())
}
