use super::YEAR;
static DAY: usize = 03;

fn chars_to_bool(inp: &str) -> Vec<Vec<bool>> {
    inp.lines()
        .map(|ls| {
            ls.trim()
                .chars()
                .map(|c| match c {
                    '.' => false,
                    '#' => true,
                    _ => unreachable!(),
                })
                .collect()
        })
        .collect()
}

fn input() -> Vec<Vec<bool>> {
    chars_to_bool(&crate::aoc::input_raw(YEAR, DAY))
}

fn part1(inputs: &Vec<Vec<bool>>) -> u32 {
    let width = inputs.len();
    let height = inputs[0].len();
    let mut sq_count = 0;

    for y in 0..height {
        for x in 0..width {
            if inputs[y][x] {
                for xx in 1..(width - x) {
                    if y + xx < height
                        && (inputs[y][x + xx] && inputs[y + xx][x] && inputs[y + xx][x + xx])
                    {
                        sq_count += 1;
                    }
                }
            }
        }
    }
    sq_count
    //  For each # in the grid
    //      find each following # on its line
    //          search down and diagonally for #'s at the same distance
}

fn part2(inputs: &Vec<Vec<bool>>) -> u32 {
    let width = inputs.len();
    let height = inputs[0].len();
    let mut sq_count = 0;

    for y in 0..height {
        for x in 0..width {
            if inputs[y][x] {
                for xx in 1..(width - x) {
                    for yy in 0..(height - y) {
                        // - Bounds check
                        // - Check right, down, diag
                        if y + xx < height
                            && y + xx + yy < height
                            && yy <= x
                            && yy <= y + xx
                            && yy <= x + xx
                        {
                            println!(
                                "Test ({}, {}) ({}, {}) xx={} yy={} : {} {} {}",
                                y,
                                x,
                                y + xx + yy,
                                x + xx - yy,
                                xx,
                                yy,
                                inputs[y + yy][x + xx],
                                inputs[y + xx][x - yy],
                                inputs[y + xx + yy][x + xx - yy]
                            );
                            if (inputs[y + yy][x + xx]
                                && inputs[y + xx][x - yy]
                                && inputs[y + xx + yy][x + xx - yy])
                            {
                                println!(
                                    "Square at ({}, {}) ({}, {}) xx={} yy={}",
                                    y,
                                    x,
                                    y + xx + yy,
                                    x + xx - yy,
                                    xx,
                                    yy
                                );
                                sq_count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("sum: {}", sq_count);
    sq_count
    //  For each # in the grid
    //      find each following # on its line
    //          search down and diagonally for #'s at the same distance
}

#[test]
fn test_2026_day3_part1() {
    let input = chars_to_bool(
        "#.#.#
    .....
    #.#.#
    .....
    #.#.#",
    );
    assert_eq!(part1(&input), 5);
    let input = chars_to_bool(
        "#####
    #####
    #####
    #####
    #####",
    );
    assert_eq!(part1(&input), 30);
}

#[test]
fn test_2026_day3_part2() {
    let input = chars_to_bool(
        "#..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#",
    );
    assert_eq!(part2(&input), 6);
    let input = chars_to_bool(
        "..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..",
    );
    assert_eq!(part2(&input), 6);
    let input = chars_to_bool(
        "#.###
        .##.#
        ##.##
        .#.#.
        .##.#",
    );
    assert_eq!(part2(&input), 5);
    let input = chars_to_bool(
        "#######
        #######
        #######
        #######
        #######
        #######
        #######",
    );
    assert_eq!(part2(&input), 196);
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
