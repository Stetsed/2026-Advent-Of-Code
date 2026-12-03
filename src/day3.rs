use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader, Read},
    println,
    process::exit,
    vec,
};

#[derive(Hash, Eq, PartialEq, Debug)]
struct Spot {
    row: usize,
    column: usize,
}
pub fn run(part: i64) {
    if (part == 1) {
        let input = include_bytes!("../inputs/day3");
        // Turn the list into an array we can use, a tree equals true, no tree equals false
        let mut field: Vec<Vec<bool>> = Vec::new();

        for lines in input.lines() {
            let mut line_vec: Vec<bool> = Vec::new();
            for spot in lines.unwrap().chars() {
                match spot {
                    '.' => line_vec.push(false),
                    '#' => line_vec.push(true),
                    _ => {}
                }
            }
            field.push(line_vec);
        }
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
        let input = include_bytes!("../inputs/day3");
        // Turn the list into an array we can use, a tree equals true, no tree equals false
        let mut field: Vec<Vec<bool>> = Vec::new();

        for lines in input.lines() {
            let mut line_vec: Vec<bool> = Vec::new();
            for spot in lines.unwrap().chars() {
                match spot {
                    '.' => line_vec.push(false),
                    '#' => line_vec.push(true),
                    _ => {}
                }
            }
            field.push(line_vec);
        }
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
                    for row_check in row + 1..total_lines {
                        for column_check in column + 1..line_length {
                            if (field[row_check][column_check]) {
                                let horizontal_distance = column_check - column;
                                let vertical_distance = row_check - row;
                                if (row_check as i32 + horizontal_distance as i32
                                    - vertical_distance as i32
                                    >= 0
                                    && column_check as i32
                                        - vertical_distance as i32
                                        - horizontal_distance as i32
                                        >= 0
                                    && row_check + horizontal_distance < total_lines
                                    && field[row_check + horizontal_distance]
                                        [column_check - vertical_distance]
                                    && field[row_check + horizontal_distance - vertical_distance]
                                        [column_check - vertical_distance - horizontal_distance])
                                {
                                    square_count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        println!("{}", square_count);
    }
    if (part == 3) {
        let input = include_bytes!("../inputs/day3");
        // We only store the trees here on each row, we want to keep it in rows even though this
        // means using 2 vec because it reduces complexity later on. Each entry is the point at
        // which it exists
        let mut field: Vec<Vec<usize>> = Vec::new();
        let mut spot_hashset: HashSet<Spot> = HashSet::new();
        let mut line_length = 0;

        for (row, line) in input.lines().enumerate() {
            let mut line_vec: Vec<usize> = Vec::new();
            let line = line.unwrap();
            line_length = line.len();
            for (column, entry) in line.chars().enumerate() {
                if (entry == '#') {
                    line_vec.push(column);
                    spot_hashset.insert(Spot { row, column });
                }
            }
            field.push(line_vec);
        }
        let total_lines = field.len();
        let mut square_count = 0;

        // We still need to first calculate the regular squares
        for row in 0..field.len() - 1 {
            for column in 0..field[row].len() {
                let column_number = field[row][column];
                if (column_number < line_length - 1) {
                    for column_check in column + 1..field[row].len() {
                        let distance = field[row][column_check] - field[row][column];
                        if (row + distance < field.len() && column_number + distance < line_length)
                        {
                            if (spot_hashset.contains(&Spot {
                                row: row + distance,
                                column: column_number,
                            }) && spot_hashset.contains(&Spot {
                                row: row + distance,
                                column: column_number + distance,
                            })) {
                                square_count += 1;
                            }
                        }
                    }
                    for further_row in row + 1..total_lines {
                        for further_column_number in &field[further_row] {
                            if (*further_column_number > column_number) {
                                let horizontal_distance = further_column_number - column_number;
                                let vertical_distance = further_row - row;
                                if (!(further_row + horizontal_distance > total_lines
                                    || ((*further_column_number as i32
                                        - vertical_distance as i32
                                        - horizontal_distance as i32)
                                        < 0)))
                                {
                                    if (spot_hashset.contains(&Spot {
                                        row: further_row + horizontal_distance,
                                        column: further_column_number - vertical_distance,
                                    }) && spot_hashset.contains(&Spot {
                                        row: further_row + horizontal_distance - vertical_distance,
                                        column: further_column_number
                                            - vertical_distance
                                            - horizontal_distance,
                                    })) {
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
