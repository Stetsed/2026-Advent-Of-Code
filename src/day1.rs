use regex::Regex;
use std::{collections::HashMap, fs::File, io::Read, process::exit};

pub async fn run(part: i64) {
    let mut input: String = String::new();
    let mut input_amount = File::open("./inputs/day1")
        .unwrap()
        .read_to_string(&mut input);

    let mut map: HashMap<i64, i64> = HashMap::new();
    for line in input.lines() {
        let number: i64 = line.parse().unwrap();
        if let Some(check_value) = map.get(&number) {
            map.insert(number, check_value + 1);
        } else {
            map.insert(number, 1);
        }
    }
    let mut collected: Vec<_> = map.iter().collect();

    if (part == 1) {
        collected.sort_by(|a, b| (b.1).cmp(a.1));
    } else if (part == 2) {
        collected.sort_by(|a, b| (a.1).cmp(b.1));
    } else {
        println!("Invalid part provided");
        exit(1);
    }

    println!(
        "The three values are: {}, {}, {} and the final calculated answer is {}",
        collected[0].0,
        collected[1].0,
        collected[2].0,
        (collected[0].0 * collected[1].0 * collected[2].0)
    );
}
