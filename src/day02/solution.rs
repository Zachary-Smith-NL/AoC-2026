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

fn get_distance_map(waypoint_pattern: &str) -> HashMap<char, HashMap<char, usize>> {
    let mut distance_map: HashMap<char, HashMap<char, usize>> = HashMap::new();
    waypoint_pattern.char_indices().for_each(|(current_idx, current_waypoint)| {
        distance_map.insert(current_waypoint, HashMap::new());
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

            distance_map.entry(current_waypoint).and_modify(|waypoint_map: &mut HashMap<char, usize>| { waypoint_map.insert(next_waypoint, distance); });
        });
    });

    distance_map
}

fn get_program_total_distance(starting_waypoint: &char, program: &str, distance_map: &HashMap<char, HashMap<char, usize>>) -> usize {
    let mut total_distance: usize = 0;
    // Add the initial jump from the starting waypoint to the first waypoint of the program
    let first_waypoint: char = if let Some(waypoint_char) = program.chars().next() { waypoint_char } else { return 0; };
    total_distance += distance_map.get(starting_waypoint).unwrap().get(&first_waypoint).unwrap();
    for (idx, current_waypoint) in program.char_indices() {
        // Should never hit the else, but it helps for debugging
        let current_waypoint_map: &HashMap<char, usize> = if let Some(waypoint_map) = distance_map.get(&current_waypoint) { waypoint_map } else { println!("Waypoint: {current_waypoint}, Index: {idx}"); continue; };
        let next_waypoint: char = if let Some(waypoint_char) = program.chars().nth(idx + 1) { waypoint_char } else { continue };
        let distance: &usize = if let Some(detected_distance) = current_waypoint_map.get(&next_waypoint) { detected_distance } else { continue };
        total_distance += distance;
    };

    total_distance
}

fn part_one(pattern: &str, program: &str , starting_waypoint: &char) -> usize {
    let distance_map: HashMap<char, HashMap<char, usize>> = get_distance_map(pattern);
    get_program_total_distance(&starting_waypoint, program, &distance_map)
}

// For part two (rearranging the program), the way to maximize distance is to do the following:
// 1. Start with every waypoint that matches the starting waypoint. This allows the distance to be
//    maximized for that specific waypoint.
// 2. Then (until there are no waypoints remaining), determine the furthest available waypoint from
//    the current waypoint. Move there next, and continue moving to that waypoint type until it isn't
//    available anymore.

fn maximum_program_distance(pattern: &str, program: &str, starting_waypoint: &char) -> usize {
    // We begin by tallying how many times each waypoint of the pattern appears in the program
    let mut waypoint_tally: HashMap<char, usize> = HashMap::new();
    pattern.chars().for_each(|waypoint_type| {
        let mut waypoint_count: usize = program.chars().filter(|waypoint_char| *waypoint_char == waypoint_type).count();
        // We count the starting waypoint in the tally as well since we'll always want to move from that waypoint to a waypoint
        // of the same type, if possible.
        if *starting_waypoint == waypoint_type {
            waypoint_count += 1;
        }
        waypoint_tally.insert(waypoint_type, waypoint_count);
    });

    let mut distance: usize = 0;

    // Then for each waypoint we add P * (T - 1) to the distance, where P is the length of the pattern and T is the tally of that waypoint
    // This is because we will always move from the current waypoint to the same waypoint whenever possible, resulting in the maximum
    // distance of the size of the pattern
    for tally in waypoint_tally.values() {
        // Skip any value of 0 so we don't panic since this should be unsigned.
        // Even if we wouldn't panic this would subtract which we don't want.
        if *tally == 0 {
            continue;
        }

        distance += pattern.len() * (tally - 1);
    }

    // Next we account for the transitions between each waypoint. How we do this is by iterating backwards over the
    // pattern. Since we'll be taking a greedy approach and always trying to go for the maximum jump all we need to
    // do is verify that each previous step has at least one value in the tally. If it doesn't, then we move back until
    // we either find one with a tally or reach the end of the list Then we subtract that number from the value we add to
    // the distance for that waypoint
    // NOTE: If the starting waypoint wasn't the first in the pattern, we'd likely need to sort the pattern so that the
    //       starting waypoint was first. However this is a solution for a fun problem that is already overengineered for
    //       fun, so I'm not going to worry about that right now.

    // End the iteration at 1 since we're checking -1
    for rev_idx in (1..pattern.len()).rev() {
        let current_waypoint_type: char = if let Some(waypoint_char) = pattern.chars().nth(rev_idx) { waypoint_char } else { println!("Couldn't find idx {rev_idx} in pattern: {pattern}"); continue; };
        let current_waypoint_tally: usize = if let Some(tally) = waypoint_tally.get(&current_waypoint_type) { *tally } else { 0 };
        // If the current waypoint in the pattern has no values, nothing will jump to it so we can ignore it
        if current_waypoint_tally == 0 {
            continue;
        }

        // Realistically I'd want to break this out into its own function to avoid having a break call in the loop, but this
        // is not necessary for a puzzle solution
        let mut jump_size: usize = 1;
        // We don't need to check the jump from the starting character to the next element for a couple reasons:
        // 1: We know the starting character will be present, so it'll always be found if we do this check
        // 2: If the second character in the pattern has no waypoints in the program then we would've exited early above anyways
        while rev_idx - jump_size > 0 {
            let previous_waypoint_type: char = if let Some(waypoint_char) = pattern.chars().nth(rev_idx - jump_size) { waypoint_char } else { continue; };
            let previous_waypoint_tally: usize = if let Some(tally) = waypoint_tally.get(&previous_waypoint_type) { *tally } else { 0 };
            // If we've found a waypoint we are jumping back to we stop incrementing the jump size.
            if previous_waypoint_tally != 0 {
                break;
            }

            // If the previous waypoint has no values increment the jump size.
            jump_size += 1;
        }

        // We also don't really need to do this check since the starting character will always be present, but
        // it doesn't hurt to do the check
        if rev_idx - jump_size > 0 {
            distance += pattern.len() - jump_size;
        }
    }

    distance
}

pub fn solve() {
    let pattern: &str = "roygbv";
    let starting_waypoint: char = 'r';
    let program: String = match read_to_string("./src/day02/input.txt") {
        Ok(input_string) => input_string,
        Err(error) => { println!("Day02 input read failed: {error}"); return; },
    };
    let part_one_total: usize = part_one(pattern, &program, &starting_waypoint);
    println!("Part 1:\t{part_one_total}");
    let part_two_total: usize = maximum_program_distance(pattern, &program, &starting_waypoint);
    println!("Part 2:\t{part_two_total}");
}