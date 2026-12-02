use regex::Regex;
use std::{collections::HashMap, fs::File, io::Read, ops::Rem, process::exit};

pub async fn run(part: i64) {
    let mut input: String = String::new();
    let mut input_amount = File::open("./inputs/day2")
        .unwrap()
        .read_to_string(&mut input);

    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];

    if (part == 1) {
        let mut current_position = 0;
        let mut steps = 0;
        let mut first = true;

        for input_char in input.trim_ascii_end().chars() {
            first = true;
            while (pattern[current_position] != input_char || first) {
                steps += 1;
                current_position += 1;
                current_position %= 6;
                first = false;
            }
        }
        println!("Got a total number of {} steps", steps);
    }
    if (part == 2) {
        let mut collected: Vec<char> = input.trim_ascii_end().chars().collect();
        let mut counts = [0, 0, 0, 0, 0, 0];
        for k in collected {
            match k {
                'r' => counts[0] += 1,
                'o' => counts[1] += 1,
                'y' => counts[2] += 1,
                'g' => counts[3] += 1,
                'b' => counts[4] += 1,
                'v' => counts[5] += 1,
                _ => exit(1),
            }
        }
        let mut current_char = 0;
        let mut steps = 0;

        steps += counts[0] * 6;
        steps += ((counts[5] - 1) * 6) + 5;
        steps += ((counts[4] - 1) * 6) + 5;
        steps += ((counts[3] - 1) * 6) + 5;
        steps += ((counts[2] - 1) * 6) + 5;
        steps += ((counts[1] - 1) * 6) + 5;

        println!("{}", steps);
    }
}
