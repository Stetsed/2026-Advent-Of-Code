use regex::Regex;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
    ops::Rem,
    process::exit,
};

pub async fn run(part: i64) {
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];

    if (part == 1) {
        let mut input: String = String::new();
        let mut input_amount = File::open("./inputs/day2")
            .unwrap()
            .read_to_string(&mut input);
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
        let mut counts = [0, 0, 0, 0, 0, 0];
        for k in BufReader::new(File::open("./inputs/day2").unwrap()).bytes() {
            match k.unwrap() as char {
                'r' => counts[0] += 1,
                'o' => counts[5] += 1,
                'y' => counts[4] += 1,
                'g' => counts[3] += 1,
                'b' => counts[2] += 1,
                'v' => counts[1] += 1,
                _ => {}
            }
        }
        let mut steps: i64 = 0;
        let mut counter: u32 = 0;
        for i in 1..counts.len() {
            if (counts[i] > 0) {
                steps += 5;
                counter += (counts[i] - 1);
            } else {
                for b in i + 1..counts.len() {
                    if (counts[b] > 0) {
                        steps -= 1;
                        break;
                    }
                }
            }
        }
        steps += (counts[0] * 6) as i64;
        steps += (counter * 6) as i64;

        let mut current_place = 0;

        println!("{}", steps);
    }
}
