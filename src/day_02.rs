use crate::day_02::Waypoint::{Blue, Green, Orange, Red, Violet, Yellow};
use rustc_hash::FxHashMap;
use std::convert::From;
use std::fs;
use time::OffsetDateTime;

#[derive(PartialEq, PartialOrd, Copy, Clone, Debug, Eq, Hash)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl From<char> for Waypoint {
    fn from(c: char) -> Self {
        match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => panic!("Unknown Waypoint Color"),
        }
    }
}

#[inline]
fn find_longest_program(program: &Vec<Waypoint>) -> Vec<Waypoint> {
    let mut waypoint_count: FxHashMap<Waypoint, i32> = FxHashMap::default();
    let mut new_program: Vec<Waypoint> = Vec::new();
    for value in program {
        waypoint_count
            .entry(*value)
            .and_modify(|key| *key += 1)
            .or_insert(1);
    }
    // We know the colour wheel, it could be derived but there's no point in this problem
    for _ in 0..*waypoint_count.get(&Waypoint::Red).unwrap_or(&0) {
        new_program.push(Red);
    }
    for _ in 0..*waypoint_count.get(&Waypoint::Violet).unwrap_or(&0) {
        new_program.push(Violet);
    }
    for _ in 0..*waypoint_count.get(&Waypoint::Blue).unwrap_or(&0) {
        new_program.push(Blue);
    }
    for _ in 0..*waypoint_count.get(&Waypoint::Green).unwrap_or(&0) {
        new_program.push(Green);
    }
    for _ in 0..*waypoint_count.get(&Waypoint::Yellow).unwrap_or(&0) {
        new_program.push(Yellow);
    }
    for _ in 0..*waypoint_count.get(&Waypoint::Orange).unwrap_or(&0) {
        new_program.push(Orange);
    }
    new_program
}

#[inline]
fn run_program(program: &[Waypoint]) -> usize {
    let mut distance = 0;
    let mut cursor = Waypoint::Red;
    program.iter().for_each(|op| {
        if *op > cursor {
            distance += *op as usize - cursor as usize;
        } else {
            distance += 6 - (cursor as usize - *op as usize);
        }
        cursor = *op;
    });
    distance
}

#[inline]
fn build_program(input: &str) -> Vec<Waypoint> {
    input.chars().map(Waypoint::from).collect()
}

pub fn run() {
    let current_time = OffsetDateTime::now_utc();

    let input: String = fs::read_to_string("./input/day_02.txt").unwrap();
    let program: Vec<Waypoint> = build_program(&input);
    let parse_time = (OffsetDateTime::now_utc() - current_time).as_seconds_f32() * 1000.0;

    let current_time = OffsetDateTime::now_utc();
    let p1 = run_program(&program);
    let p1_time = (OffsetDateTime::now_utc() - current_time).as_seconds_f32() * 1000.0;

    let current_time = OffsetDateTime::now_utc();
    let p2 = run_program(&find_longest_program(&program));
    let p2_time = (OffsetDateTime::now_utc() - current_time).as_seconds_f32() * 1000.0;

    println!(
        "DAY 02 - Runtime: {:.3} ms (Parse: {:.3} ms, P1: {:.3} ms, P2: {:.3} ms)",
        parse_time + p1_time + p2_time,
        parse_time,
        p1_time,
        p2_time
    );
    println!("PART 1: {}", p1);
    println!("PART 2: {}", p2);
}

#[cfg(test)]
mod tests {
    use crate::day_02::{build_program, find_longest_program, run_program};

    #[test]
    fn test_part_1() {
        assert_eq!(run_program(&build_program("rrbbyy")), 16);
        assert_eq!(run_program(&build_program("roygbv")), 11);
        assert_eq!(run_program(&build_program("vbgyor")), 30);
        assert_eq!(run_program(&build_program("vvvvvv")), 35);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(
            run_program(&find_longest_program(&build_program("rybryb"))),
            32
        );
        assert_eq!(
            run_program(&find_longest_program(&build_program("vrvbvg"))),
            33
        );
        assert_eq!(
            run_program(&find_longest_program(&build_program("groovyyoyo"))),
            55
        );
        assert_eq!(
            run_program(&find_longest_program(&build_program("roygbvroygbvroygbv"))),
            103
        );
    }
}
