use std::collections::HashMap;
use std::cmp::Ordering;
use std::fs::read_to_string;

// Waypoints follow a pattern of 6 colors, [r, o, y, g, b, v]
// Each pair of location/destination waypoint has a defined distance from one another
// because of this. Therefore there is no need to actually create an input tape
// simulating the pattern, we can just get the distance based on the current and next
// waypoint.

// We'll want to have the distance map be generated based on an input since we'll likely
// encounter a change in that pattern for part 2.

fn get_distance_map(waypoint_pattern: &str) -> HashMap<(char, char), usize> {
    let mut distance_map: HashMap<(char, char), usize> = HashMap::new();
    waypoint_pattern.char_indices().for_each(|(current_idx, current_waypoint)| {
        waypoint_pattern.char_indices().for_each(|(next_idx, next_waypoint)| {
            let distance = match current_idx.cmp(&next_idx) {
                // If the index is equal, the distance is the length of the pattern since it'll
                // need a full cycle
                Ordering::Equal => waypoint_pattern.len(),
                // If the current waypoint's index is smaller than the next waypoint's, the
                // distance is just the difference between them
                Ordering::Less => next_idx - current_idx,
                // Finally, if the current waypoint's index is greater than the next waypoint's,
                // it'll mean that we wrap over the end of the pattern to reach this waypoint again.
                // This means that the distance is equal to a full cycle minus the difference between
                // the waypoints.
                Ordering::Greater => waypoint_pattern.len() - (current_idx - next_idx),
            };

            distance_map.insert((current_waypoint, next_waypoint), distance);
        });
    });

    distance_map
}

fn get_program_total_distance(starting_waypoint: &char, program: &str, distance_map: &HashMap<(char, char), usize>) -> usize {
    let mut total_distance: usize = 0;
    // Add the initial jump from the starting waypoint to the first waypoint of the program
    let first_waypoint: char = if let Some(waypoint_char) = program.chars().next() { waypoint_char } else { return 0; };
    total_distance += distance_map.get(&(*starting_waypoint, first_waypoint)).unwrap();
    for (idx, current_waypoint) in program.char_indices() {
        let next_waypoint: char = if let Some(waypoint_char) = program.chars().nth(idx + 1) { waypoint_char } else { continue };
        let distance: &usize = if let Some(detected_distance) = distance_map.get(&(current_waypoint, next_waypoint)) { detected_distance } else { continue };
        println!("Current: {current_waypoint}, Next: {next_waypoint} | Distance: {distance}");
        total_distance += distance;
    };

    total_distance
}

pub fn part_one() -> usize {
    let pattern: &str = "roygbv";
    let program: String = match read_to_string("./src/day02/input.txt") {
        Ok(input_string) => input_string,
        Err(error) => { println!("Day02 input read failed: {error}"); return 0; },
    };
    let starting_waypoint: char = 'r';
    let distance_map: HashMap<(char, char), usize> = get_distance_map(pattern);
    get_program_total_distance(&starting_waypoint, &program, &distance_map)
}

pub fn solve() {
    let part_one_total: usize = part_one();
    println!("Part 1:\t{part_one_total}");
}