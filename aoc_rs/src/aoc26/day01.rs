use std::{assert_eq, collections::HashMap};

use super::YEAR;
static DAY: usize = 01;

fn input() -> Vec<u32> {
    crate::aoc::input_raw(YEAR, DAY)
        .lines()
        .map(|ls| ls.parse::<_>().unwrap())
        .collect()
}

// Count all distinct IDs and return the multiple of the three most common IDs.
fn part1(inputs: &Vec<u32>) -> u32 {
    let mut ids: HashMap<u32, i32> = HashMap::new();
    for n in inputs {
        *ids.entry(*n).or_insert(1) += 1;
    }
    let mut ids_vec = ids.iter().collect::<Vec<_>>();
    ids_vec.sort_by(|a, b| b.1.cmp(a.1)); // Sort descending by count
    ids_vec[0].0 * ids_vec[1].0 * ids_vec[2].0
}

// Count all distinct IDs and return the multiple of the three least common IDs.
fn part2(inputs: &Vec<u32>) -> u32 {
    let mut ids: HashMap<u32, i32> = HashMap::new();
    for n in inputs {
        *ids.entry(*n).or_insert(1) += 1;
    }
    let mut ids_vec = ids.iter().collect::<Vec<_>>();
    ids_vec.sort_by(|a, b| a.1.cmp(b.1)); // Sort ascending by count
    ids_vec[0].0 * ids_vec[1].0 * ids_vec[2].0
}

#[test]
fn test_2026_day1_part1() {
    // TODO
    let testcase = Vec::from([
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ]);
    assert_eq!(part1(&testcase), 186276);
}

#[test]
fn test_2026_day1_part2() {
    // TODO
}

#[allow(unused)]
pub fn run() {
    use std::time::SystemTime;
    let start = SystemTime::now();
    print!("Parsing input . . .");
    let inputs = input();
    println!("{:?}", start.elapsed().unwrap());
    let pt_start = SystemTime::now();
    let res = part1(&inputs);
    print!("{} Day {} part 1: ", YEAR, DAY);
    println!("{}", res);
    println!("Took {:?}", pt_start.elapsed().unwrap());
    let pt_start = SystemTime::now();
    let res = part2(&inputs);
    print!("{} Day {} part 2: ", YEAR, DAY);
    println!("{}", res);
    println!("Took {:?}", pt_start.elapsed().unwrap());
    println!("Total time: {:?}", start.elapsed().unwrap());
}
