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
        // We split this into one that stores only where there are trees and one that stores
        // everything this allows us to search in a more optimal pattern. And it has a set capacity
        // because it avoids reallocations
        let mut field: Vec<Vec<usize>> = Vec::with_capacity(1024);
        let mut full_field: Vec<Vec<bool>> = Vec::with_capacity(1024);
        let mut line_length = 0;

        for (row, line) in input.lines().enumerate() {
            let mut line_vec: Vec<usize> = Vec::with_capacity(1024);
            let mut full_line_vec: Vec<bool> = Vec::with_capacity(1024);
            let line = line.unwrap();
            line_length = line.len();
            for (column, entry) in line.chars().enumerate() {
                if (entry == '#') {
                    line_vec.push(column);
                    full_line_vec.push(true);
                } else if (entry == '.') {
                    full_line_vec.push(false);
                }
            }
            field.push(line_vec);
            full_field.push(full_line_vec);
        }
        let total_lines = field.len();
        let mut square_count = 0;

        // We still need to first calculate the regular squares
        for row in 0..field.len() - 1 {
            for column in 0..field[row].len() {
                let column_number = field[row][column];
                if (column_number < line_length - 1) {
                    optimized_regular(
                        &field,
                        &full_field,
                        line_length,
                        &mut square_count,
                        row,
                        column,
                        column_number,
                    );
                    optimized_rotated(
                        &field,
                        &full_field,
                        line_length,
                        total_lines,
                        &mut square_count,
                        row,
                        column_number,
                    );
                }
            }
        }
        println!("{}", square_count);
    }
}

fn optimized_regular(
    field: &[Vec<usize>],
    full_field: &[Vec<bool>],
    line_length: usize,
    square_count: &mut i32,
    row: usize,
    column: usize,
    column_number: usize,
) {
    for column_check in column + 1..field[row].len() {
        let distance = field[row][column_check] - field[row][column];
        if (row + distance < field.len()
            && column_number + distance < line_length
            && full_field[row + distance][column_number]
            && full_field[row + distance][column_number + distance])
        {
            *square_count += 1;
        }
    }
}

fn optimized_rotated(
    field: &[Vec<usize>],
    full_field: &[Vec<bool>],
    line_length: usize,
    total_lines: usize,
    square_count: &mut i32,
    row: usize,
    column_number: usize,
) {
    for (further_row, row_data) in field.iter().enumerate().skip(row + 1) {
        let vertical_distance = further_row - row;
        for further_column_number in row_data {
            if (*further_column_number > column_number) {
                let horizontal_distance = further_column_number - column_number;
                // If our distance horizontally grows too much we know we won't be able to continue
                // because of our limit on the vertical axis so no point continuing to look for a
                // bigger one. Also if our current column would end up violating the left side
                // boundary increasing this wouldn't solve that.
                let first_subtract_horizontal =
                    *further_column_number as i64 - vertical_distance as i64;
                let second_subtract_horizontal =
                    first_subtract_horizontal - horizontal_distance as i64;

                let first_addition_vertical = further_row + horizontal_distance;
                if (first_addition_vertical >= total_lines
                    || (second_subtract_horizontal < 0)
                    || (first_subtract_horizontal < 0))
                {
                    break;
                }
                let second_subtract_vertical =
                    first_addition_vertical as i64 - vertical_distance as i64;
                if (full_field[first_addition_vertical][first_subtract_horizontal as usize]
                    && full_field[second_subtract_vertical as usize]
                        [second_subtract_horizontal as usize])
                {
                    *square_count += 1;
                }
                // Cursed UNSAFE version
                // unsafe {
                //     if (*(full_field
                //         .get_unchecked(first_addition_vertical)
                //         .get_unchecked(first_subtract_horizontal as usize))
                //         && *(full_field
                //             .get_unchecked(second_subtract_vertical as usize)
                //             .get_unchecked(second_subtract_horizontal as usize)))
                //     {
                //         *square_count += 1;
                //     }
                // }
            }
        }
    }
}
