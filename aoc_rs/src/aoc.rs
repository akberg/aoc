use std::fs;
use std::io::{prelude::*, BufReader};

// Puzzle input methods

/// Load the input file for the given day and year
pub fn input_file(day: usize, year: usize) -> std::io::Result<fs::File> {
    let filename = format!("../inputs/{}/day{:02}.txt", year, day);
    fs::File::open(filename)
}

/// Load the input for the given day and year, lines of input file as a vector
/// of strings.
pub fn input(day: usize, year: usize) -> Vec<String> {
    //let filename = format!("../inputs/{}/day{:02}.txt", year, day);
    //let f = fs::File::open(filename).unwrap();
    let f = BufReader::new(input_file(day, year).unwrap());
    f.lines()
        .map(|s| s.unwrap()) //to_string())
        .collect::<Vec<String>>()
}

pub fn input_raw_legacy(day: i32) -> String {
    let filename = format!("inputs/day{}.txt", day);
    fs::read_to_string(filename).unwrap()
}

pub fn input_raw(year: usize, day: usize) -> String {
    let filename = format!("../inputs/{}/day{:02}.txt", year, day);
    fs::read_to_string(filename).unwrap()
}

pub fn _test_input_file(day: i32, test: i32) -> std::io::Result<fs::File> {
    let filename = format!("inputs/day{}test{}.txt", day, test);
    fs::File::open(filename)
}

pub fn _test_input(day: usize, year: usize, test: usize) -> Vec<String> {
    let filename = format!("../inputs/{}/day{}test{}.txt", year, day, test);
    let f = fs::File::open(filename).unwrap();
    let f = BufReader::new(f);
    f.lines()
        .map(|s| s.unwrap()) //to_string())
        .collect::<Vec<String>>()
}

pub fn _test_input_raw(day: i32, test: i32) -> String {
    let filename = format!("inputs/day{}test{}.txt", day, test);
    fs::read_to_string(filename).unwrap()
}

#[allow(unused)]
/// Print a 2D-array, usually of chars, usually used to represent some kind of
/// map or image.
pub fn print_img<T: std::fmt::Display>(img: &Vec<Vec<T>>) {
    for i in 0..img.len() {
        for j in 0..img[0].len() {
            print!("{}", img[i][j]);
        }
        println!("");
    }
}
