use advent_of_code::aoc_2026::*;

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
    let result = day1::run(1, input);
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
    let result = day1::run(2, input);
    assert_eq!(result, 193050);
}

#[test]
fn part1_day2_2026_t() {
    let input1 = "roygbv";
    let input2 = "vbgyor";
    let input3 = "vvvvvv";

    let result1 = day2::run(1, input1);
    let result2 = day2::run(1, input2);
    let result3 = day2::run(1, input3);
    assert_eq!(result1, 11);
    assert_eq!(result2, 30);
    assert_eq!(result3, 35);
}

#[test]
fn part2_day2_2026_t() {
    let input1 = "vrvbvg";
    let input2 = "groovyyoyo";
    let input3 = "roygbvroygbvroygbv";

    let result1 = day2::run(2, input1);
    let result2 = day2::run(2, input2);
    let result3 = day2::run(2, input3);
    assert_eq!(result1, 33);
    assert_eq!(result2, 55);
    assert_eq!(result3, 103);
}

#[test]
fn part1_day3_2026_t() {
    let input1 = "#...#
                        .....
                        .....
                        .....
                        #...#";
    let input2 = "#...#
                        .....
                        ..#.#
                        .....
                        #.#.#";
    let input3 = "#.#.#
                        .....
                        #.#.#
                        .....
                        #.#.#";

    let result1 = day3::run(1, &input1.replace("  ", ""));
    let result2 = day3::run(1, &input2.replace("  ", ""));
    let result3 = day3::run(1, &input3.replace("  ", ""));
    assert_eq!(result1, 1);
    assert_eq!(result2, 2);
    assert_eq!(result3, 5);
}

#[test]
fn part2_day3_2026_t() {
    let input1 = "#...#
                        .....
                        .....
                        .....
                        #...#";
    let input2 = "#..#..#
                        .......
                        .......
                        #..#..#
                        .......
                        .......
                        #..#..#";
    let input3 = "#######
                        #######
                        #######
                        #######
                        #######
                        #######
                        #######";

    let result1 = day3::run(2, &input1.replace("  ", ""));
    let result2 = day3::run(2, &input2.replace("  ", ""));
    let result3 = day3::run(2, &input3.replace("  ", ""));
    assert_eq!(result1, 1);
    assert_eq!(result2, 6);
    assert_eq!(result3, 196);
}

#[test]
fn part1_day4_2026_t() {
    let input1 = "rgbrgbrgbr";
    let input2 = "?rv";
    let input3 = "o??v???y";
    let input4 = "??bg?v??";
    let input5 = "??b?????";
    let input6 = "???";

    let result1 = day4::run(1, input1);
    let result2 = day4::run(1, input2);
    let result3 = day4::run(1, input3);
    let result4 = day4::run(1, input4);
    let result5 = day4::run(1, input5);
    let result6 = day4::run(1, input6);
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

    let result1 = day4::run(2, input1);
    assert_eq!(result1, 16);
}

#[test]
fn part1_day5_2026_t() {
    let input1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    let result1 = day5::run(1, input1);
    assert_eq!(result1, 4268);
}

#[test]
fn part2_day5_2026_t() {
    let input1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    let result1 = day5::run(2, input1);
    assert_eq!(result1, 35332647);
}
