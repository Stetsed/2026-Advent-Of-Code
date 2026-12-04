use std::{collections::HashMap, fs::File, io::Read, process::exit, string};

use itertools::{Combinations, Itertools};

const MAX_INSTRUCTION_LENGTH: usize = 16;

pub fn run(part: i64) {
    let mut input: String = String::new();
    let mut input_amount = File::open("./inputs/day4")
        .unwrap()
        .read_to_string(&mut input);

    let charachter_set = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut instructions = 0;

    if (part == 1) {
        for mut line in input.lines() {
            let chars: Vec<char> = line.chars().collect();
            let mut charachters: Vec<char> = Vec::new();
            for char in line.chars() {
                if !charachters.contains(&char) && charachter_set.contains(&char) {
                    charachters.push(char);
                }
            }
            // If it's less than or equal to 1 the instructions are always 1
            if (charachters.len() <= 1) {
                instructions += 1;
                println!("Instructions for {} is 1 charachter", line,);
                continue;
            }
            // If the amount of charachters is equal to the length of the string then we know the length
            // is that count
            if (charachters.len() == line.len()) {
                instructions += charachters.len();
                println!("Instructions for {} is itself", line);
                continue;
            }

            for i in 1..line.len() + 1 {
                let mut pattern: Vec<char> = vec!['?'; line.len()];
                let mut usable = true;
                for b in 0..line.len() {
                    if (chars[b] != '?') {
                        if (pattern[b % i] == '?') {
                            pattern[b % i] = chars[b];
                        } else if (pattern[b % i] != chars[b]) {
                            usable = false;
                        }
                    }
                }
                if (usable) {
                    println!("{} {:?} {}", line, pattern, i);
                    instructions += i;
                    break;
                }
            }
        }
    } else if (part == 2) {
        let line = input.replace("\n", "");
        let chars: Vec<char> = line.chars().collect();
        let mut charachters: Vec<char> = Vec::new();
        for char in line.chars() {
            if !charachters.contains(&char) && charachter_set.contains(&char) {
                charachters.push(char);
            }
        }
        for i in 1..line.len() + 1 {
            let mut pattern: Vec<char> = vec!['?'; line.len()];
            let mut usable = true;
            for b in 0..line.len() {
                if (chars[b] != '?') {
                    if (pattern[b % i] == '?') {
                        pattern[b % i] = chars[b];
                    } else if (pattern[b % i] != chars[b]) {
                        usable = false;
                    }
                }
            }
            if (usable) {
                println!("{} {:?} {}", line, pattern, i);
                instructions += i;
                break;
            }
        }
    }
    println!("{}", instructions);
}
