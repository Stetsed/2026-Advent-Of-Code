use std::{collections::HashMap, fs::File, io::Read, process::exit, string};

const MAX_INSTRUCTION_LENGTH: usize = 16;

pub fn run(part: i64, input: &str) -> i64 {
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
                continue;
            }
            // If the amount of charachters is equal to the length of the string then we know the length
            // is that count
            if (charachters.len() == line.len()) {
                instructions += charachters.len();
                continue;
            }

            pattern_matcher(&mut instructions, line, chars);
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
        pattern_matcher(&mut instructions, &line, chars);
    }
    instructions as i64
}

fn pattern_matcher(instructions: &mut usize, line: &str, chars: Vec<char>) {
    for i in 2..line.len() + 1 {
        let mut pattern: Vec<char> = vec!['?'; line.len()];
        let mut usable = true;
        for b in 0..line.len() {
            if (chars[b] != '?') {
                if (pattern[b % i] == '?') {
                    pattern[b % i] = chars[b];
                } else if (pattern[b % i] != chars[b]) {
                    usable = false;
                    break;
                }
            }
        }
        if (usable) {
            *instructions += i;
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test::Bencher;

    #[test]
    fn part1_day4_2026_t() {
        let input1 = "rgbrgbrgbr";
        let input2 = "?rv";
        let input3 = "o??v???y";
        let input4 = "??bg?v??";
        let input5 = "??b?????";
        let input6 = "???";

        let result1 = run(1, input1);
        let result2 = run(1, input2);
        let result3 = run(1, input3);
        let result4 = run(1, input4);
        let result5 = run(1, input5);
        let result6 = run(1, input6);
        assert_eq!(result1, 3);
        assert_eq!(result2, 2);
        assert_eq!(result3, 5);
        assert_eq!(result4, 4);
        assert_eq!(result5, 1);
        assert_eq!(result6, 1);
    }

    #[test]
    fn part2_day4_2026_t() {
        let input1 = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

        let result1 = run(2, input1);
        assert_eq!(result1, 16);
    }

    #[bench]
    fn part1_day4_2026(b: &mut Bencher) {
        let mut input: String = String::new();
        File::open("./inputs/day4")
            .unwrap()
            .read_to_string(&mut input);
        b.iter(|| run(1, &input))
    }

    #[bench]
    fn part2_day4_2026(b: &mut Bencher) {
        let mut input: String = String::new();
        File::open("./inputs/day4")
            .unwrap()
            .read_to_string(&mut input);
        b.iter(|| run(2, &input))
    }
}
