use std::{collections::HashMap, fs::File, io::Read, println, process::exit, vec};

pub fn run(part: i64) {
    let mut input: String = String::new();
    let input_amount = File::open("./inputs/day3")
        .unwrap()
        .read_to_string(&mut input);

    // Turn the list into an array we can use, a tree equals true, no tree equals false
    let mut field: Vec<Vec<bool>> = Vec::new();

    for lines in input.lines() {
        let mut line_vec: Vec<bool> = Vec::new();
        for spot in lines.chars() {
            match spot {
                '.' => line_vec.push(false),
                '#' => line_vec.push(true),
                _ => {}
            }
        }
        field.push(line_vec);
    }
    if (part == 1) {
        let total_lines = field.len();
        let line_length = field[0].len();
        let mut square_count = 0;

        // We loop through all except the right side and bottom side because those can't form any more squares
        for row in 0..field.len() - 1 {
            for column in 0..field[row].len() - 1 {
                if (field[row][column]) {
                    for column_check in column + 1..field[row].len() {
                        if (field[row][column_check]) {
                            let distance = column_check - column;
                            if (row + distance >= total_lines) {
                                // This means this distance is too great and we wouldn't be able to find
                                // a square
                                continue;
                            }
                            if (field[row + distance][column]
                                && field[row + distance][column_check])
                            {
                                square_count += 1;
                            }
                        }
                    }
                }
            }
        }
        println!("{}", square_count);
    }
    if (part == 2) {
        let total_lines = field.len();
        let line_length = field[0].len();
        let mut square_count = 0;

        // We still need to first calculate the regular squares
        for row in 0..field.len() - 1 {
            for column in 0..field[row].len() - 1 {
                if (field[row][column]) {
                    for column_check in column + 1..field[row].len() {
                        if (field[row][column_check]) {
                            let distance = column_check - column;
                            if (row + distance >= total_lines) {
                                // This means this distance is too great and we wouldn't be able to find
                                // a square
                                continue;
                            }
                            if (field[row + distance][column]
                                && field[row + distance][column_check])
                            {
                                square_count += 1;
                            }
                        }
                    }
                }
            }
        }

        // To calculate the sideways squares we need to look at an angle and then repeat our earlier
        // jump algorithm.
        for row in 0..field.len() - 1 {
            for column in 0..field[row].len() - 1 {
                if (field[row][column]) {
                    // We need to search all possible diagonals
                    for row_check in row + 1..total_lines {
                        for column_check in column + 1..line_length {
                            if (field[row_check][column_check]) {
                                let horizontal_distance = column_check - column;
                                let vertical_distance = row_check - row;
                                if (row_check as i32 + horizontal_distance as i32
                                    - vertical_distance as i32
                                    >= 0
                                    && row_check + horizontal_distance < total_lines
                                    && column_check as i32
                                        - vertical_distance as i32
                                        - horizontal_distance as i32
                                        >= 0)
                                {
                                    if (field[row_check + horizontal_distance]
                                        [column_check - vertical_distance]
                                        && field
                                            [row_check + horizontal_distance - vertical_distance]
                                            [column_check
                                                - vertical_distance
                                                - horizontal_distance])
                                    {
                                        square_count += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        println!("{}", square_count);
    }
}
