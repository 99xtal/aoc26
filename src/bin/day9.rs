use std::{char, env, error::Error, fs};

fn solve(input: &str) -> (i64, i64) {
    let mut grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut num_changes = 1;
    while num_changes > 0 {
        num_changes = deduce_traces(&mut grid);
    }

    let cost = calculate_cost(&grid);
    (cost.try_into().unwrap(), 0)
}

fn calculate_cost(grid: &Vec<Vec<char>>) -> usize {
    let mut cost = 0;

    for row in 0..grid.len() {
        for (col, tile) in grid[row].iter().enumerate() {
            let position_factor = (row + 1) + (col * 1000);
            cost += match tile {
                '|' => 2*position_factor,
                '-' => 3*position_factor,
                'F' => 5*position_factor,
                '7' => 7*position_factor,
                'L' => 11*position_factor,
                'J' => 13*position_factor,
                _ => 0
            }
        }
    }

    cost
}

fn is_obstruction_from_below(tile: char) -> bool {
    tile == '#' || tile == 'J' || tile == 'L' || tile == '-'
}

fn is_obstruction_from_above(tile: char) -> bool {
    tile == '#' || tile == 'F' || tile == '7' || tile == '-'
}

fn is_obstruction_from_right(tile: char) -> bool {
    tile == '#' || tile == 'J' || tile == '7' || tile == '|'
}

fn is_obstruction_from_left(tile: char) -> bool {
    tile == '#' || tile == 'F' || tile == 'L' || tile == '|'
}

fn is_connection_from_right(tile: char) -> bool {
    tile == '-' || tile == 'F' || tile == 'L'
}

fn is_connection_from_left(tile: char) -> bool {
    tile == '-' || tile == '7' || tile == 'J'
}

fn is_connection_from_above(tile: char) -> bool {
    tile == '|' || tile == 'J' || tile == 'L'
}

fn is_connection_from_below(tile: char) -> bool {
    tile == '|' || tile == 'F' || tile == '7'
}

fn deduce_traces(grid: &mut Vec<Vec<char>>) -> usize {
    let grid_height = grid.len();
    let grid_width = grid[0].len();
    let mut num_changes = 0;

    for y in 0..grid_height {
        for x in 0..grid_width {
            if grid[y][x] != '.' {
                continue;
            }

            let above = y.checked_sub(1).map_or('#', |prev_y| char_at(grid, (x, prev_y)));
            let to_right = char_at(grid, (x + 1, y));
            let below = char_at(grid, (x, y + 1));
            let to_left = x.checked_sub(1).map_or('#', |prev_x| char_at(grid, (prev_x, y)));

            if (is_obstruction_from_below(above) && is_obstruction_from_right(to_left))
            || (is_connection_from_above(below) && is_connection_from_left(to_right)) {
                grid[y][x] = 'F';
                num_changes += 1;
            }

            if (is_obstruction_from_below(above) && is_obstruction_from_left(to_right))
            || (is_connection_from_right(to_left) && is_connection_from_above(below)) {
                grid[y][x] = '7';
                num_changes += 1;
            }

            if (is_obstruction_from_above(below) && is_obstruction_from_right(to_left))
            || (is_connection_from_left(to_right) && is_connection_from_below(above)) {
                grid[y][x] = 'L';
                num_changes += 1;
            }

            if (is_obstruction_from_above(below) && is_obstruction_from_left(to_right))
            || (is_connection_from_right(to_left) && is_connection_from_below(above)) {
                grid[y][x] = 'J';
                num_changes += 1;
            };

            if (is_obstruction_from_left(to_right) && is_obstruction_from_right(to_left))
            || (is_connection_from_above(below) && is_connection_from_below(above))  {
                grid[y][x] = '|';
                num_changes += 1;
            }

            if (is_obstruction_from_above(below) && is_obstruction_from_below(above))
            || (is_connection_from_right(to_left) && is_connection_from_left(to_right)) {
                grid[y][x] = '-';
                num_changes += 1;
            }
        }
    }

    num_changes
}

fn char_at(grid: &Vec<Vec<char>>, coord: (usize, usize)) -> char {
    let (x, y) = coord;
    let grid_height = grid.len();
    let grid_width = grid[0].len();

    if x >= grid_width || y >= grid_height {
        return '#';
    }

    return grid[y][x];
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or("Missing path argument")?;
    let file_content = fs::read_to_string(path)?;
    let (part_1, part_2) = solve(&file_content);
    println!("Part 1: {part_1}\nPart 2: {part_2}");
    Ok(())
}