use std::fs::read_to_string;

// I think the strategy here is to check left, down, and diagonal for each coordinate.
// If there exists a tree at equal distance [cX+X, cY], and [cX, c+Y], AND a tree at [cX+X,cY+Y] then
// we have a square

const TREE_CHARACTER: char = '#';

#[derive(Debug)]
enum WhichCorner {
    Leftmost,
    Rightmost,
}

fn convert_input_to_2d_vector(input_lines: Vec<String>) -> Vec<Vec<char>> {
    let mut grid: Vec<Vec<char>> = Vec::new();
    input_lines.iter().for_each(|line| {
        let grid_row: Vec<char> = line.chars().filter(|char| *char != '\n').collect();
        grid.push(grid_row);
    });

    grid
}

fn count_squares(grid: &Vec<Vec<char>>) -> usize {
    // Assume the grid is a square for simplicity.
    if grid.len() != grid[0].len() {
        println!("Grid is not a square!!");
        return 0;
    }

    let mut square_count: usize = 0;
    for x in 0..grid.len() {
        for y in 0..grid[0].len() {
            // Iterate over the grid and look for trees.
            if grid[x][y] != TREE_CHARACTER {
                // Inverted check to reduce nesting
                continue;
            }

            // If we find a tree, check all indices between the next
            // index in the row and the end of the row for a tree.
            // Because we're looking for squares we apply the same check to
            // the column as well.
            // We use U as a modifier because of this, and need it to range from 0 to N where
            // N + y = the length of the row.
            for u in 1..(grid[0].len() - y) {
                // If the modifier is beyond the height of the grid then we know we can't find a square.
                if x + u >= grid.len() {
                    break;
                }

                let tree_in_row: bool = grid[x][y + u] == TREE_CHARACTER;
                let tree_in_column: bool = grid[x + u][y] == TREE_CHARACTER;
                let tree_at_diagonal: bool = grid[x + u][y + u] == TREE_CHARACTER;
                if tree_in_row && tree_in_column && tree_at_diagonal {
                    square_count += 1;
                }
            }
        }
    }

    square_count
}

// Ok part two is a bit annoying. My first thought is to check euclidean distance but that probably fall apart with
// the opposite corner. I think the best way to do it would be to "walk" through the corners. When a tree is found
// check for all trees at any relative X position that have a greater Y position. If the relative X position is less
// than the original tree, we would have found the leftmost corner of a valid square, and if its greater we found
// the rightmost corner of a valid square. We then either add or subtract the Y distance from the X of the newly
// found corner depending on whether we found the leftmost or rightmost, and in both cases we add the X distance to
// Y. If we find a tree, we've found the diagonal to the original corner we found. Finally we apply that same distance
// to the original coordinates, and if we find a tree we have a complete square.

fn count_rotated_squares(grid: &Vec<Vec<char>>) -> usize {
    // Assume the grid is a square for simplicity.
    if grid.len() != grid[0].len() {
        println!("Grid is not a square!!");
        return 0;
    }

    let mut square_count: usize = 0;
    // Iterate over the grid to search for a "starting" corner
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] != TREE_CHARACTER {
                continue;
            }

            //println!("Found starting tree at: {x}, {y}");

            // If we've found a tree, we try to find another corner that has a greater Y coordinate
            for u in 0..grid[0].len() {
                if u == x {
                    continue;
                }
                // look for y range current_y + 1 -> max_y
                for v  in 1..(grid.len() - y) {
                    let new_y: usize = y + v;
                    if grid[new_y][u] == TREE_CHARACTER {
                        // If we find a tree character with a greater Y, attempt to walk over
                        // the corners.
                        let which_corner: WhichCorner = if u < x { WhichCorner::Leftmost } else { WhichCorner::Rightmost };
                        //println!("Found tree for {which_corner:?} at: {u}, {new_y}");

                        // If we can't reach the y coord that a potential diagonal corner would be at, there's no tree
                        // We only need to check the Y on this one because it'll be the greatest Y of the square
                        let x_distance: usize = if u > x { u - x } else { x - u };
                        if new_y + x_distance >= grid[0].len() {
                            //println!("Can't get to diagonal");
                            continue;
                        }
                        // The same goes for if we can't reach the X coordinate of the corner opposite to the one we found.
                        // Again we don't need to check that X is in bounds for the diagonal corner because the left/right are
                        // the extremes for that coordinate
                        match which_corner {
                            // If we found the leftmost corner, the corner opposite will be the original x coordinate + the y distance
                            WhichCorner::Leftmost => if x + v >= grid.len() { continue; },
                            // If we found the rightmost corner, the corner opposite will be the original x coordinate - the y distance
                            WhichCorner::Rightmost => if x < v { continue; },
                        }

                        // Now that we know all the potential corner locations are in-bounds, lets check for them
                        let diagonal_has_tree: bool = match which_corner {
                            WhichCorner::Leftmost => grid[new_y + x_distance][u + v] == TREE_CHARACTER,
                            WhichCorner::Rightmost=> grid[new_y + x_distance][u - v] == TREE_CHARACTER,
                        };

                        let opposite_has_tree: bool = match which_corner {
                            WhichCorner::Leftmost => grid[y + x_distance][x + v] == TREE_CHARACTER,
                            WhichCorner::Rightmost => grid[y + x_distance][x - v] == TREE_CHARACTER,
                        };

                        if diagonal_has_tree && opposite_has_tree {
                            //println!("Counted!");
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }

    square_count
}

pub fn solve() {
    let mut raw_input: Vec<String> = Vec::new();
    for line in read_to_string("./src/day03/input.txt").unwrap().lines() {
        raw_input.push(line.to_string());
    }

    let input_grid: Vec<Vec<char>> = convert_input_to_2d_vector(raw_input);
    let part_one_result: usize = count_squares(&input_grid);
    println!("Part 1:\t{part_one_result}");
    // I recognize that it double-counts but I don't want to fix that atm, so just divide by 2 lol
    let part_two_result: usize = (count_rotated_squares(&input_grid) / 2) + part_one_result;
    println!("Part 2:\t{part_two_result}")
}