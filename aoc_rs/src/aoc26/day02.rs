use super::YEAR;
static DAY: usize = 02;

static WP_R: i32 = 0;
static WP_O: i32 = 1;
static WP_Y: i32 = 2;
static WP_G: i32 = 3;
static WP_B: i32 = 4;
static WP_V: i32 = 5;
static WP_WRAP: i32 = WP_V + 1;

fn str_to_wp_ints(prog: &str) -> Vec<i32> {
    prog.trim()
        .chars()
        .map(|c| match c {
            'r' => WP_R,
            'o' => WP_O,
            'y' => WP_Y,
            'g' => WP_G,
            'b' => WP_B,
            'v' => WP_V,
            _ => unreachable!(),
        })
        .collect()
}

fn input() -> Vec<i32> {
    str_to_wp_ints(&crate::aoc::input_raw(YEAR, DAY))
}

fn part1(inputs: &Vec<i32>) -> u32 {
    let mut src = WP_R;
    let mut len = 0;
    for wp in inputs {
        if *wp > src {
            len += wp - src;
        } else {
            len += WP_WRAP + (wp - src);
        }
        src = *wp;
    }
    len as u32
}

fn part2(inputs: &Vec<i32>) -> u32 {
    let mut waypoints = [0; WP_WRAP as usize];
    for i in inputs {
        waypoints[*i as usize] += 1;
    }
    let mut res = 0
        // Starting at R/0, one extra loop
        + 6 * (if waypoints[0] > 0 { 1 } else { 0 })
        // Loop count for each colour
        + 6 * waypoints.iter().map(|w| 1.max(*w) - 1).sum::<u32>();
    let rest = waypoints.iter().filter(|w| **w > 0).count() as u32;
    if waypoints[1] > 0 {
        res += ((rest - 1) * 5 - (WP_WRAP as u32 - rest)) as u32;
    } else {
        res += ((rest - 1) * 5) as u32;
    }
    res
}

#[test]
fn test_2026_day2_part1() {
    let i = str_to_wp_ints("roygbv");
    assert_eq!(part1(&i), 11);
    let i = str_to_wp_ints("vbgyor");
    assert_eq!(part1(&i), 30);
    let i = str_to_wp_ints("vvvvvv");
    assert_eq!(part1(&i), 35);
}

#[test]
fn test_2026_day2_part2() {
    let i = str_to_wp_ints("vrvbvg");
    assert_eq!(part2(&i), 32);
    let i = str_to_wp_ints("vrvbvg");
    assert_eq!(part2(&i), 33);
    let i = str_to_wp_ints("groovyyoyo");
    assert_eq!(part2(&i), 55);
    let i = str_to_wp_ints("roygbvroygbvroygbv");
    assert_eq!(part2(&i), 103);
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
