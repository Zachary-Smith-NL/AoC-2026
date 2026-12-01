use std::collections::HashMap;
use std::fs::read_to_string;

enum Significance {
    MostCommon,
    LeastCommon,
}

fn tally_ids(ids: &Vec<u32>) -> Vec<(u32, u32)> {
    let mut id_tally: HashMap<u32, u32> = HashMap::new();
    ids.iter()
        .for_each(|id: &u32| {
            *id_tally.entry(id.to_owned()).or_insert(0) += 1;
        });
    
    id_tally.into_iter().collect()
}

fn get_significant_ids(num_ids: usize, significance: Significance, mut tallied_ids: Vec<(u32, u32)>) -> Vec<u32> {
    tallied_ids.sort_by(|a: &(u32, u32), b: &(u32, u32)| { 
        match significance {
            Significance::LeastCommon => a.1.cmp(&b.1),
            Significance::MostCommon => b.1.cmp(&a.1) 
        }
    });
    tallied_ids.iter().take(num_ids).map(|tallied_id: &(u32, u32)| tallied_id.0).collect()
}

fn part_one(ids: &Vec<u32>) -> String {
    let tallied_ids: Vec<(u32, u32)> = tally_ids(&ids);
    let collected_ids: Vec<u32> = get_significant_ids(3, Significance::MostCommon, tallied_ids);
    let mut solution: u32 = 1;
    collected_ids.iter().for_each(|id: &u32| solution *= id);
    solution.to_string()
}

fn part_two(ids: &Vec<u32>) -> String {
    let tallied_ids: Vec<(u32, u32)> = tally_ids(&ids);
    let collected_ids: Vec<u32> = get_significant_ids(3, Significance::LeastCommon, tallied_ids);
    let mut solution: u32 = 1;
    collected_ids.iter().for_each(|id: &u32| solution *= id);
    solution.to_string()
}

pub fn solve() {
    let mut ids: Vec<u32> = Vec::new();
    for line in read_to_string("./src/day01/input.txt").unwrap().lines() {
        ids.push(line.parse().unwrap())
    }

    let part_one_result = part_one(&ids);
    let part_two_result = part_two(&ids);

    println!("Part 1:\t{part_one_result}\nPart 2:\t{part_two_result}");
}