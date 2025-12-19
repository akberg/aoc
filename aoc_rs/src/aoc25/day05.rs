use std::collections::HashSet;

use itertools::Itertools;

use super::YEAR;
static DAY: usize = 05;

fn input() -> String {
    crate::aoc::input_raw(YEAR, DAY)
        //.lines()
        //.map(|ls| ls.parse::<_>().unwrap())
        //.collect()
}

fn part1(inputs: &str) -> usize {
    let (ranges, ids) = inputs.split_once("\n\n").unwrap();
    let ranges = ranges.lines().map(|line| {
        let (s, e) = line.trim().split_once("-").unwrap();
        (s.parse::<usize>().unwrap())..=(e.parse::<usize>().unwrap())
    }).collect::<Vec<_>>();
    ids.lines()
        .filter_map(|id| id.trim().parse::<usize>().ok()) // Parse number
        .filter(|id| ranges.iter().any(|r| r.contains(id))) // Filter for IDs present in any ID range
        .count()
}

fn part2(inputs: &str) -> usize {
    let (ranges, _ids) = inputs.split_once("\n\n").unwrap();
    let mut ranges = ranges.lines().map(|line| {
        let (s, e) = line.trim().split_once("-").unwrap();
        ((s.parse::<usize>().unwrap()), (e.parse::<usize>().unwrap()), true)
    }).collect::<Vec<(usize, usize, bool)>>();

    for i in 0..ranges.len() {
        if ranges[i].2 {
            for r in 0..ranges.len() {
                if ranges[r].2 && i != r {
                    if ranges[r].1 >= ranges[i].0 && ranges[r].0 <= ranges[i].1 {
                        ranges[i].0 = ranges[i].0.min(ranges[r].0);
                        ranges[i].1 = ranges[i].1.max(ranges[r].1);
                        ranges[r].2 = false;
                    }
                    // if ranges[r].0 <= ranges[i].1 {
                    //     ranges[r].2 = false;
                    // }
                }
            }
        }
    }
    println!("{:?}", ranges);
    ranges.iter().filter(|r| r.2).map(|r| r.1 - r.0 + 1).sum()
}
// 354931635331794 too high

#[test]
fn test_2025_day5_part1() {
    let inputs = "3-5
        10-14
        16-20
        12-18

        1
        5
        8
        11
        17
        32";
    assert_eq!(part1(inputs), 3);
}

#[test]
fn test_2025_day5_part2() {
    let inputs = "3-5
        10-14
        16-20
        12-18

        1
        5
        8
        11
        17
        32";
    assert_eq!(part2(inputs), 14);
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


