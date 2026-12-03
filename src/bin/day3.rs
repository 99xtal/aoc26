use std::{collections::HashSet, env, error::Error, fs};

#[derive(Debug, Eq, Hash, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn solve(input: &str) -> (i64, i64) {
    let mut trees: HashSet<Point> = HashSet::new();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert(Point { x: x as i32, y: y as i32 });
            }
        }
    }

    let mut square_count = 0;
    let mut axis_square_count = 0;
    for p in &trees {
        for q in &trees {
            if q == p {
                continue;
            }

            // treat the vector p -> q as a potential side of a square
            let dx = q.x - p.x;
            let dy = q.y - p.y;

            let opposite_points = [
                Point {
                    x: p.x - dy,
                    y: p.y + dx,
                },
                Point {
                    x: q.x - dy,
                    y: q.y + dx,
                }
            ];

            if opposite_points.iter().all(|op| trees.contains(op)) {
                square_count += 1;

                if p.x == q.x || p.y == q.y {
                    axis_square_count += 1;
                }
            }

        }
    }

    let num_axis_squares = axis_square_count / 4;
    let num_squares = square_count / 4;
    (num_axis_squares, num_squares)
}

fn main() -> Result<(), Box<dyn Error>> {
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
    fn day_3_part_1_example_1() {
        const EXAMPLE: &str = "#...#
.....
.....
.....
#...#";
        let (part_1, _) = solve(EXAMPLE);
        assert_eq!(part_1, 1);
    }

    #[test]
    fn day_3_part_1_example_2() {
        const EXAMPLE: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let (part_1, _) = solve(EXAMPLE);
        assert_eq!(part_1, 2);
    }

    #[test]
    fn day_3_part_1_example_3() {
        const EXAMPLE: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
        let (part_1, _) = solve(EXAMPLE);
        assert_eq!(part_1, 5);
    }

    #[test]
    fn day_3_part_1_example_4() {
        const EXAMPLE: &str = "#####
#####
#####
#####
#####";
        let (part_1, _) = solve(EXAMPLE);
        assert_eq!(part_1, 30);
    }

    #[test]
    fn day_3_part_2_example_1() {
        const EXAMPLE: &str = "#######
#######
#######
#######
#######
#######
#######";
        let (_, part_2) = solve(EXAMPLE);
        assert_eq!(part_2, 196);
    }

}