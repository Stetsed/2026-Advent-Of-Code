#![allow(dead_code, unused, clippy::collapsible_if)]
#![feature(int_roundings)]
mod aoc_2026;
use std::{fs::File, io::Read, process::exit};

pub use crate::aoc_2026::*;
fn main() {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day5") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }

    println!("{}", day5::run(2, &input));
}
