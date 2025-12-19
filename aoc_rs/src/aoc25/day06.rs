use super::YEAR;
static DAY: usize = 06;

fn input() -> String {
    crate::aoc::input_raw(YEAR, DAY)
}

fn part1(inputs: &str) -> usize {
    let problems = inputs.lines().map(|line| line.split_whitespace().collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut results = problems[0].iter().map(|i| i.parse::<usize>().unwrap()).collect::<Vec<_>>();
    let ops = problems[problems.len()-1].iter().map(|i| i.chars().next().unwrap()).collect::<Vec<_>>();

    for i in 1..problems.len() - 1 {
        for j in 0..results.len() {
            if ops[j] == '+' {
                results[j] += problems[i][j].parse::<usize>().unwrap();
            } else {
                results[j] *= problems[i][j].parse::<usize>().unwrap();
            }
        }
    }
    results.iter().sum()
}

fn part2(inputs: &str) -> usize {
    let inputs = inputs.lines().map(|line| line.chars().collect::<Vec<_>>()).collect::<Vec<_>>();
    let width = inputs.len();
    let length = inputs.iter().map(|line| line.len()).max().unwrap();
    let mut sum = 0;
    // println!("l={} w={}\n{:?}", length, width, inputs);

    let mut operands = vec![];
    for i in (0..length).rev() {
        let op = *inputs[width-1].get(i).unwrap_or(&' ');
        let mut opnd = 0;
        for j in 0..width-1 {
            if let Some(x) = inputs[j].get(i).unwrap_or(&' ').to_digit(10) {
                opnd = opnd * 10 + x as usize;
            }
        }
        if opnd > 0 {
            // println!("Found operand {} at i={}", opnd, i);
            // Don't push the divider line as a zero
            operands.push(opnd);
        }

        if op != ' ' {
            // println!("{} {:?}", op, operands);
            let res: usize = operands.clone().into_iter().reduce(|acc, e| if op == '+' { acc + e } else { acc * e}).unwrap();
            sum += res;
            operands.clear();
        }
    }
    sum
}

#[test]
fn test_2025_day6_part1() {
    let inputs = "123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +  ";
    assert_eq!(part1(inputs), 4277556);
}

#[test]
fn test_2025_day6_part2() {
    let inputs = "123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +  ";
    assert_eq!(part2(inputs), 3263827);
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


