mod days;
mod utils;

use crate::days::day01::*;
use crate::days::day02::*;
use crate::days::day03::*;
use crate::utils::*;

use std::env;

fn day01() {
    let data = read_lines();
    println!("{:?}", get_day01(&data, false).unwrap());
    println!("{:?}", get_day01(&data, true).unwrap());
}

fn day02() {
    let data = read_lines();
    println!("{:?}", get_day02(&data, false).unwrap());
    println!("{:?}", get_day02(&data, true).unwrap());
}

fn day03() {
    let data = read_lines();
    println!("{:?}", get_day03(&data).unwrap());
    //println!("{:?}", get_day03(&data, true).unwrap());
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match args[1].as_str() {
        "01" => day01(),
        "02" => day02(),
        "03" => day03(),
        _ => return
    };
}
