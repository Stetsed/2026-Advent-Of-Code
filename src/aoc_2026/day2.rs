use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
    ops::Rem,
    process::exit,
};

pub fn run(part: i64, input: &str) -> i64 {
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
        steps
    } else if (part == 2) {
        let mut counts = [0, 0, 0, 0, 0, 0];
        for k in input.bytes() {
            match k as char {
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
                for b in counts.iter().skip(i + 1) {
                    if (*b > 0) {
                        steps -= 1;
                        break;
                    }
                }
            }
        }
        steps += (counts[0] * 6) as i64;
        steps += (counter * 6) as i64;

        let mut current_place = 0;
        steps
    } else {
        panic!("Invalid part received for day 2 {}", part);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test::Bencher;

    #[test]
    fn part1_day2_2026_t() {
        let input1 = "roygbv";
        let input2 = "vbgyor";
        let input3 = "vvvvvv";

        let result1 = run(1, input1);
        let result2 = run(1, input2);
        let result3 = run(1, input3);
        assert_eq!(result1, 11);
        assert_eq!(result2, 30);
        assert_eq!(result3, 35);
    }

    #[test]
    fn part2_day2_2026_t() {
        let input1 = "vrvbvg";
        let input2 = "groovyyoyo";
        let input3 = "roygbvroygbvroygbv";

        let result1 = run(2, input1);
        let result2 = run(2, input2);
        let result3 = run(2, input3);
        assert_eq!(result1, 33);
        assert_eq!(result2, 55);
        assert_eq!(result3, 103);
    }

    #[bench]
    fn part1_day2_2026(b: &mut Bencher) {
        let mut input: String = String::new();
        if let Ok(mut file) = File::open("./inputs/day2") {
            file.read_to_string(&mut input);
        } else {
            exit(0);
        }
        b.iter(|| run(1, &input))
    }

    #[bench]
    fn part2_day2_2026(b: &mut Bencher) {
        let mut input: String = String::new();
        if let Ok(mut file) = File::open("./inputs/day2") {
            file.read_to_string(&mut input);
        } else {
            exit(0);
        }
        b.iter(|| run(2, &input))
    }
}
