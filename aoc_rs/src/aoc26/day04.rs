use std::collections::HashSet;

use super::YEAR;
static DAY: usize = 04;

fn input() -> Vec<String> {
    crate::aoc::input_raw(YEAR, DAY).trim()
        .lines()
        .map(|ls| ls.to_owned())
        .collect()
}

// Compute the shortest sequence that can fill in the blanks ('?') of the
// given line.
fn instr_len(line: &str) -> usize {
    let chars_present = line.chars().filter(|c| *c != '?').collect::<HashSet<_>>();
    if chars_present.len() < 2 {
        return 1_usize // With none or one unique colour present, only one instruction is needed.
    }
    'seq_len: for n in 2..line.len() {
        let mut seq = vec!['?'; n];
        for (i, c) in line.chars().enumerate() {
            let idx = i % n;
            if seq[idx] == '?' {
                seq[idx] = c;
            } else if c != '?' && seq[idx] != c {
                // Sequence broken
                // println!("seq is {:?} but {} -> {} is {}", seq, i, idx, c);
                continue 'seq_len;
            }
        }
        // 'inner successfully completed
        // println!("{} -> {} ({})", line, seq.iter().collect::<String>(), n);
        return n
    }
    return line.len()
}

// Sum instruction length of each line.
fn part1(inputs: &Vec<String>) -> usize {
    inputs.iter().map(|line| instr_len(line)).sum::<_>()
}

// Merge lines into one, and compute instruction length.
fn part2(inputs: &Vec<String>) -> usize {
    let barcode = inputs.join("");
    instr_len(&barcode)
}

#[test]
fn test_2026_day4_part1() {
    assert_eq!(instr_len(&"rgbrgbrgbr"), 3);
    assert_eq!(instr_len("?rv"), 2);
    assert_eq!(instr_len("??bg?v??"), 4);
    assert_eq!(instr_len("??b?????"), 1);
    assert_eq!(instr_len("????"), 1);
}

#[test]
fn test_2026_day4_part2() {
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
