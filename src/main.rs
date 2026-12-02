#![allow(dead_code, unused)]
pub mod day1;
pub mod day2;
use regex::Regex;
use std::{fs::File, io::Read};

#[tokio::main]
async fn main() {
    day2::run(2).await;
}
