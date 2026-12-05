#![allow(dead_code, unused, clippy::collapsible_if)]
#![feature(int_roundings)]
mod aoc_2026;
pub use crate::aoc_2026::*;
fn main() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    day5::run(2, input);
}
