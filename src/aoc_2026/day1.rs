use std::{collections::HashMap, fs::File, io::Read, process::exit};
pub fn run(part: i64, input: &str) -> i64 {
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
        panic!("Invalid part provided for day 1 {}", part);
    }
    (collected[0].0 * collected[1].0 * collected[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use test::Bencher;

    #[test]
    fn part1_day1_2026_t() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let result = run(1, input);
        assert_eq!(result, 186276);
    }

    #[test]
    fn part2_day1_2026_t() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let result = run(2, input);
        assert_eq!(result, 193050);
    }

    #[bench]
    fn part1_day1_2026(b: &mut Bencher) {
        let mut input: String = String::new();
        if let Ok(mut file) = File::open("./inputs/day1") {
            file.read_to_string(&mut input);
        } else {
            exit(0);
        }
        b.iter(|| run(1, &input))
    }

    #[bench]
    fn part2_day1_2026(b: &mut Bencher) {
        let mut input: String = String::new();
        if let Ok(mut file) = File::open("./inputs/day1") {
            file.read_to_string(&mut input);
        } else {
            exit(0);
        }
        b.iter(|| run(2, &input))
    }
}
