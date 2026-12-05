use advent_of_code::aoc_2026::*;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::process::exit;
use std::{fs::File, io::Read};

fn part1_day1_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day1") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(1);
    }
    b.bench_function("part1_day1_2026", |a| {
        a.iter(|| day1::run(black_box(1), &input))
    });
}

fn part2_day1_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day1") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(1);
    }
    b.bench_function("part2_day1_2026", |a| {
        a.iter(|| day1::run(black_box(2), &input))
    });
}
criterion_group!(day1_2026, part1_day1_2026, part2_day1_2026);

fn part1_day2_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day2") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    b.bench_function("part1_day2_2026", |a| {
        a.iter(|| day2::run(black_box(2), &input))
    });
}

fn part2_day2_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day2") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    b.bench_function("part2_day2_2026", |a| {
        a.iter(|| day2::run(black_box(2), &input))
    });
}

criterion_group!(day2_2026, part1_day2_2026, part2_day2_2026);

fn part1_day3_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day3") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    b.bench_function("part1_day3_2026", |a| {
        a.iter(|| day3::run(black_box(1), &input))
    });
}

fn part2_day3_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day3") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    b.bench_function("part2_day3_2026", |a| {
        a.iter(|| day3::run(black_box(2), &input))
    });
}

criterion_group!(day3_2026, part1_day3_2026, part2_day3_2026);

fn part1_day4_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day4") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    b.bench_function("part1_day4_2026", |a| {
        a.iter(|| day4::run(black_box(1), &input))
    });
}

fn part2_day4_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day4") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    b.bench_function("part2_day4_2026", |a| {
        a.iter(|| day4::run(black_box(2), &input))
    });
}

criterion_group!(day4_2026, part1_day4_2026, part2_day4_2026);

fn part1_day5_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day5") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    b.bench_function("part1_day5_2026", |a| {
        a.iter(|| day5::run(black_box(1), &input))
    });
}

fn part2_day5_2026(b: &mut Criterion) {
    let mut input: String = String::new();
    if let Ok(mut file) = File::open("./inputs/day5") {
        file.read_to_string(&mut input).unwrap();
    } else {
        exit(0);
    }
    b.bench_function("part2_day5_2026", |a| {
        a.iter(|| day5::run(black_box(2), &input))
    });
}

criterion_group!(day5_2026, part1_day5_2026, part2_day5_2026);

criterion_main!(day1_2026, day2_2026, day3_2026, day4_2026, day5_2026);
