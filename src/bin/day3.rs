use std::{collections::HashSet, env, error::Error, fs};

#[derive(Debug, Eq, Hash, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn solve(input: &str) -> (i64, i64) {
    let trees: HashSet<Point> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| {
                (c == '#').then_some(Point { x: x as i32, y: y as i32 })
            })
        })
        .collect();

    let mut square_count = 0;
    let mut axis_square_count = 0;
    for p in &trees {
        for q in &trees {
            if q == p { continue; }

            // treat the vector p -> q as a potential side of a square
            let dx = q.x - p.x;
            let dy = q.y - p.y;

            // skip already checked sides
            if dx <= 0 || dy < 0 { continue; }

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

                if dy == 0 {
                    axis_square_count += 1;
                }
            }

        }
    }

    (axis_square_count, square_count)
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