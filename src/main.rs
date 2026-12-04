// #![allow(dead_code, unused, clippy::collapsible_if)]
#![feature(test)]
mod aoc_2026;
pub use crate::aoc_2026::*;
fn main() {
    let input = include_str!("../inputs/day4");
    day4::run(2, input);
}
