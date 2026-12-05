#[derive(Debug, Clone, Copy)]
struct Operation<'a> {
    name: &'a str,
    function: fn(&mut i64, i64, i64),
    number1: i64,
    number2: i64,
}
use core::num;

use itertools::*;
use regex::regex;

pub fn run(part: i64, input: &str) -> i64 {
    let mut operations: Vec<Operation> = Vec::new();

    for operation in input.split(' ') {
        parse_operation(&mut operations, operation);
    }

    for operation in &operations {
        println!("{:?}", operation);
    }

    if (part == 1) {
        let mut numbers: Vec<i64> = Vec::new();

        let max_operations = 3;
        for operation_set in (1..=3).map(|_| &operations).multi_cartesian_product() {
            let mut calculated_value = 0;
            for op in operation_set {
                // print!("| {} {} {} |", op.name, op.number1, op.number2);
                (op.function)(&mut calculated_value, op.number1, op.number2);
            }
            // println!("| {} |", calculated_value);
            // println!("--------------");
            if (!numbers.contains(&calculated_value)) {
                numbers.push(calculated_value);
            }
        }
        numbers.sort();
        return numbers.iter().sum::<i64>();
    }
    if (part == 2) {
        // We are writing a maze solving algorithm, start with 1, then pick the next, if it works
        // continue, repeat this until smth doesn't work, such cases are:
        // Going from number A to number A
        // Going from number A to a number >= 10000
        let mut value = 0;
        let mut previous_value = 0;
        let mut current_path_spot = 0;
        let mut numbers: Vec<i64> = Vec::new();
        let mut path: Vec<(usize, i64)> = Vec::new();
        path.push((0, 0));
        loop {}

        return numbers.iter().sum::<i64>();
    }
    0
}

fn parse_operation(operations: &mut Vec<Operation>, operation: &str) {
    let re_append = regex!(r"\[([0-9])\]");
    let re_multiply = regex!(r"\[\*([0-9])\]");
    let re_divide = regex!(r"\[/([0-9])\]");
    let re_substitude = regex!(r"\[([0-9])->([0-9])\]");
    let match_octal = "oct";
    let match_shift = "bksp";
    if let Some(capture) = re_append.captures(operation) {
        println!(
            "{} is Append {}",
            operation,
            capture.get(1).unwrap().as_str().parse::<i64>().unwrap()
        );
        let op = Operation {
            name: "Append",
            function: append_number,
            number1: capture.get(1).unwrap().as_str().parse().unwrap(),
            number2: i64::MAX,
        };
        operations.push(op);
    } else if let Some(capture) = re_multiply.captures(operation) {
        println!(
            "{} is multiply {}",
            operation,
            capture.get(1).unwrap().as_str().parse::<i64>().unwrap()
        );
        let op = Operation {
            name: "Multiply",
            function: multiply_number,
            number1: capture.get(1).unwrap().as_str().parse().unwrap(),
            number2: i64::MAX,
        };
        operations.push(op);
    } else if let Some(capture) = re_divide.captures(operation) {
        println!(
            "{} is divide {}",
            operation,
            capture.get(1).unwrap().as_str().parse::<i64>().unwrap()
        );
        let op = Operation {
            name: "Divide",
            function: divide_number,
            number1: capture.get(1).unwrap().as_str().parse().unwrap(),
            number2: i64::MAX,
        };
        operations.push(op);
    } else if let Some(capture) = re_substitude.captures(operation) {
        println!(
            "{} is substitude {} with {}",
            operation,
            capture.get(1).unwrap().as_str().parse::<i64>().unwrap(),
            capture.get(2).unwrap().as_str().parse::<i64>().unwrap()
        );
        let op = Operation {
            name: "Substitute",
            function: subsitute_number,
            number1: capture.get(1).unwrap().as_str().parse().unwrap(),
            number2: capture.get(2).unwrap().as_str().parse().unwrap(),
        };
        operations.push(op);
    } else if operation.contains(match_octal) {
        println!("{} is octal", operation);
        let op = Operation {
            name: "Octal",
            function: octal_number,
            number1: i64::MAX,
            number2: i64::MAX,
        };
        operations.push(op);
    } else if operation.contains(match_shift) {
        println!("{} is shift", operation);
        let op = Operation {
            name: "Shift",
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
    let mut modified = current_value.to_string();
    if modified.len() <= 1 {
        *current_value = 0;
        return;
    }
    modified.pop();
    *current_value = modified.parse().unwrap();
}

fn octal_number(current_value: &mut i64, dummy: i64, dummy2: i64) {
    let mut modified = current_value.to_string();
    *current_value = format!("{:o}", *current_value).parse().unwrap();
}

fn subsitute_number(current_value: &mut i64, from: i64, to: i64) {
    let mut modified = current_value.to_string();
    *current_value = modified
        .replace(&from.to_string(), &to.to_string())
        .parse()
        .unwrap();
}

fn divide_number(current_value: &mut i64, dividing_number: i64, dummy: i64) {
    *current_value = current_value.div_floor(dividing_number);
}

fn multiply_number(current_value: &mut i64, multiplication_number: i64, dummy: i64) {
    *current_value *= multiplication_number;
}

fn append_number(current_value: &mut i64, number_selected: i64, dummy: i64) {
    let mut modified = current_value.to_string();
    modified.push(number_selected.to_string().remove(0));
    *current_value = modified.parse().unwrap();
}
