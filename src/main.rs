#![allow(dead_code, unused)]
pub mod day1;
pub use day1::*;
use regex::Regex;
use std::{fs::File, io::Read};

#[tokio::main]
async fn main() {
    day1::run(2).await;
}
