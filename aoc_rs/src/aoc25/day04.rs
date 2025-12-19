use super::YEAR;
static DAY: usize = 04;

fn input() -> Vec<Vec<bool>> {
    crate::aoc::input_raw(YEAR, DAY)
        .lines()
        .map(|ls| ls.trim().chars().map(|c| c == '@').collect())
        .collect()
}

fn part1(inputs: &Vec<Vec<bool>>) -> u32 {
    let height = inputs.len();
    let width = inputs[0].len();
    let mut sum = 0;
    // for i in 0..height {
    //     for j in 0..width {
    //         print!("{}", inputs[i][j] as u32);
    //     }
    //     println!("");
    // }
    // println!("");
    for i in 0..height {
        for j in 0..width {
            let count = (
                if j == 0 { 0 } else { inputs[i][j-1] as u32 } +
                if i == 0 { 0 } else { inputs[i-1][j] as u32 } +
                if j+1 == width { 0 } else { inputs[i][j+1] as u32 } +
                if i+1 == height { 0 } else { inputs[i+1][j] as u32 } +
                if j == 0 || i == 0 { 0 } else { inputs[i-1][j-1] as u32 } +
                if i == 0 || j+1 == width { 0 } else { inputs[i-1][j+1] as u32 } +
                if j == 0 || i+1 == height { 0 } else { inputs[i+1][j-1] as u32 } +
                if i+1 == height || j+1 == width { 0 } else { inputs[i+1][j+1] as u32 }
            );
            // print!("{}", if inputs[i][j] { count } else { 0 });
            if count < 4 && inputs[i][j] {
                sum += 1;
            }
        }
        // println!("");
    }
    sum
}

fn part2(inputs: &Vec<Vec<bool>>) -> u32 {
    let mut map = inputs.clone();
    let height = map.len();
    let width = map[0].len();
    let mut sum = 0;
    // for i in 0..height {
    //     for j in 0..width {
    //         print!("{}", map[i][j] as u32);
    //     }
    //     println!("");
    // }
    // println!("");

    // TODO: Now, remove those and repeat
    loop {
        let mut partsum = 0;
        let mut rm = Vec::<(usize, usize)>::new();
        for i in 0..height {
            for j in 0..width {
                let count = (
                    if j == 0 { 0 } else { map[i][j-1] as u32 } +
                    if i == 0 { 0 } else { map[i-1][j] as u32 } +
                    if j+1 == width { 0 } else { map[i][j+1] as u32 } +
                    if i+1 == height { 0 } else { map[i+1][j] as u32 } +
                    if j == 0 || i == 0 { 0 } else { map[i-1][j-1] as u32 } +
                    if i == 0 || j+1 == width { 0 } else { map[i-1][j+1] as u32 } +
                    if j == 0 || i+1 == height { 0 } else { map[i+1][j-1] as u32 } +
                    if i+1 == height || j+1 == width { 0 } else { map[i+1][j+1] as u32 }
                );
                // print!("{}", if map[i][j] { count } else { 0 });
                if count < 4 && map[i][j] {
                    partsum += 1;
                    rm.push((i,j));
                }
            }
            // println!("");
        }
        sum += partsum;
        // println!("\n+ {} -> {} \n", partsum, sum);
        if partsum == 0 { break }
        for (i,j) in rm {
            map[i][j] = false;
        }
    }
    sum
}

#[test]
fn test_2025_day4_part1() {
    let inputs = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.".lines()
        .map(|ls| ls.chars().map(|c| c == '@').collect())
        .collect();
    assert_eq!(part1(&inputs), 13)
}

#[test]
fn test_2025_day4_part2() {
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


