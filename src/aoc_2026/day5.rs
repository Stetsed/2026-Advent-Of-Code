#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Operations {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    Shift,
}

#[derive(Debug, Clone, Copy)]
struct Operation {
    optype: Operations,
    function: fn(&mut i64, i64, i64),
    number1: i64,
    number2: i64,
}
use core::num;
use std::collections::HashSet;

use itertools::*;
use regex::regex;

pub fn run(part: i64, input: &str) -> i64 {
    let mut operations: Vec<Operation> = Vec::new();

    for operation in input.split(' ') {
        parse_operation(&mut operations, operation);
    }

    if (part == 1) {
        let mut numbers: Vec<i64> = Vec::new();

        let max_operations = 3;
        for operation_set in (1..=3).map(|_| &operations).multi_cartesian_product() {
            let mut calculated_value = 0;
            for op in operation_set {
                (op.function)(&mut calculated_value, op.number1, op.number2);
            }
            if (!numbers.contains(&calculated_value)) {
                numbers.push(calculated_value);
            }
        }
        numbers.sort();
        return numbers.iter().sum::<i64>();
    }
    if (part == 2) {
        // We need breadth first search instead of depth, because it is simply too large for depth
        let mut current_path_spot = 0;
        let mut numbers: [bool; 10000] = [false; 10000];
        let mut current_value_set: Vec<i64> = Vec::with_capacity(10000);
        let mut next_cycle_values: Vec<i64> = Vec::with_capacity(10000);
        next_cycle_values.push(0);

        loop {
            current_value_set.clear();
            current_value_set = next_cycle_values.clone();
            let mut any_valid = false;
            operation_looping(
                &operations,
                &mut numbers,
                &current_value_set,
                &mut next_cycle_values,
                &mut any_valid,
            );
            if (!any_valid) {
                break;
            }
        }
        let mut sum = 0;
        for num in numbers.iter().enumerate() {
            if (*num.1) {
                sum += num.0;
            }
        }
        sum as i64
    } else {
        panic!("Part is not valid");
    }
}

fn operation_looping(
    operations: &Vec<Operation>,
    numbers: &mut [bool],
    current_value_set: &Vec<i64>,
    next_cycle_values: &mut Vec<i64>,
    any_valid: &mut bool,
) {
    for op in operations {
        for num in current_value_set {
            let mut calc = *num;
            (op.function)(&mut calc, op.number1, op.number2);
            if (calc < 10000 && !numbers[calc as usize]) {
                next_cycle_values.push(calc);
                numbers[calc as usize] = true;
                *any_valid = true;
            }
        }
    }
}

fn parse_operation(operations: &mut Vec<Operation>, operation: &str) {
    let re_append = regex!(r"\[([0-9])\]");
    let re_multiply = regex!(r"\[\*([0-9])\]");
    let re_divide = regex!(r"\[/([0-9])\]");
    let re_substitude = regex!(r"\[([0-9])->([0-9])\]");
    let match_octal = "oct";
    let match_shift = "bksp";
    if let Some(capture) = re_append.captures(operation) {
        let op = Operation {
            optype: Operations::Append,
            function: append_number,
            number1: capture.get(1).unwrap().as_str().parse().unwrap(),
            number2: i64::MAX,
        };
        operations.push(op);
    } else if let Some(capture) = re_multiply.captures(operation) {
        let op = Operation {
            optype: Operations::Multiply,
            function: multiply_number,
            number1: capture.get(1).unwrap().as_str().parse().unwrap(),
            number2: i64::MAX,
        };
        operations.push(op);
    } else if let Some(capture) = re_divide.captures(operation) {
        let op = Operation {
            optype: Operations::Divide,
            function: divide_number,
            number1: capture.get(1).unwrap().as_str().parse().unwrap(),
            number2: i64::MAX,
        };
        operations.push(op);
    } else if let Some(capture) = re_substitude.captures(operation) {
        let op = Operation {
            optype: Operations::Replace,
            function: subsitute_number,
            number1: capture.get(1).unwrap().as_str().parse().unwrap(),
            number2: capture.get(2).unwrap().as_str().parse().unwrap(),
        };
        operations.push(op);
    } else if operation.contains(match_octal) {
        let op = Operation {
            optype: Operations::Octal,
            function: octal_number,
            number1: i64::MAX,
            number2: i64::MAX,
        };
        operations.push(op);
    } else if operation.contains(match_shift) {
        let op = Operation {
            optype: Operations::Shift,
            function: shift_number,
            number1: i64::MAX,
            number2: i64::MAX,
        };
        operations.push(op);
    } else {
        panic!("Unrecognized operation {}", operation);
    }
}

fn shift_number(current_value: &mut i64, dummy: i64, dummy2: i64) {
    // If our value is 0..9 then a shift will make it 0, this skips needing to make a string
    if (*current_value < 10) {
        *current_value = 0;
        return;
    }
    let mut modified = current_value.to_string();
    modified.pop();
    *current_value = modified.parse().unwrap();
}

fn octal_number(current_value: &mut i64, dummy: i64, dummy2: i64) {
    // If our value is 0..8 then our octal value is the same
    if (*current_value < 9) {
        return;
    }
    let mut non_octal = *current_value;
    let mut octal = 0;
    let mut loops = 0;
    while (non_octal > 0) {
        let remainder = non_octal % 8;
        non_octal = non_octal.div_floor(8);
        octal += remainder * 10i64.pow(loops);
        loops += 1;
    }
    *current_value = octal;
}

fn subsitute_number(current_value: &mut i64, from: i64, to: i64) {
    // If our value is 0..9 and it equals our from value, we can switch, if it doesn't we know it
    // will no-op
    if (*current_value < 10) {
        if (*current_value == from) {
            *current_value = to;
        }
        return;
    }
    let mut new_value: i64 = 0;
    for (n, mut c) in current_value.to_string().chars().rev().enumerate() {
        if ((c as i64 - 0x30) == from) {
            c = (to + 0x30) as u8 as char;
        }
        new_value += (c as i64 - 0x30) * 10i64.pow(n as u32);
    }
    *current_value = new_value;
}

fn divide_number(current_value: &mut i64, dividing_number: i64, dummy: i64) {
    if (*current_value <= 1) {
        *current_value = 0;
        return;
    }
    *current_value = current_value.div_floor(dividing_number);
}

fn multiply_number(current_value: &mut i64, multiplication_number: i64, dummy: i64) {
    if (*current_value == 0) {
        return;
    } else if *current_value == 1 {
        *current_value = multiplication_number;
    }
    *current_value *= multiplication_number;
}

fn append_number(current_value: &mut i64, number_selected: i64, dummy: i64) {
    *current_value = *current_value * 10 + number_selected;
}
