
use rustc_hash::FxHashMap;
use std::fs;
use time::OffsetDateTime;

fn parse_crates(input: &str, frequencies: &mut FxHashMap<i32, i32>) {
    let crates: Vec<i32> = input.lines().map(|x| x.parse::<i32>().unwrap()).collect();
    for value in crates {
        frequencies
            .entry(value)
            .and_modify(|key| *key += 1)
            .or_insert(1);
    }
}

fn product_least_n(frequencies: &FxHashMap<i32, i32>, n: usize) -> i32 {
    let mut sorted: Vec<_> = frequencies.iter().collect();
    sorted.sort_by_key(|x| x.1);
    sorted.iter().take(n).map(|x| x.0).product()
}

fn product_top_n(frequencies: &FxHashMap<i32, i32>, n: usize) -> i32 {
    let mut sorted: Vec<_> = frequencies.iter().collect();
    sorted.sort_by_key(|x| x.1);
    sorted.reverse();
    sorted.iter().take(n).map(|x| x.0).product()
}

pub fn run() {
    let current_time = OffsetDateTime::now_utc();

    let input: String = fs::read_to_string("./input/day_01.txt").unwrap();
    let mut frequencies: FxHashMap<i32, i32> = FxHashMap::default();
    parse_crates(&input, &mut frequencies);
    let parse_time = (OffsetDateTime::now_utc() - current_time).as_seconds_f32() * 1000.0;

    let current_time = OffsetDateTime::now_utc();
    let p1 = product_top_n(&frequencies, 3);
    let p1_time = (OffsetDateTime::now_utc() - current_time).as_seconds_f32() * 1000.0;

    let current_time = OffsetDateTime::now_utc();
    let p2 = product_least_n(&frequencies, 3);
    let p2_time = (OffsetDateTime::now_utc() - current_time).as_seconds_f32() * 1000.0;

    println!(
        "DAY 01 - Runtime: {:.3} ms (Parse: {:.3} ms, P1: {:.3} ms, P2: {:.3} ms)",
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
    use rustc_hash::FxHashMap;
    use crate::day_01::{parse_crates, product_least_n, product_top_n};

    const EXAMPLE_INPUT: &str = "57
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

    #[test]
    fn test_part_1() {
        let mut frequencies: FxHashMap<i32, i32> = FxHashMap::default();
        parse_crates(EXAMPLE_INPUT, &mut frequencies);
        assert_eq!(product_top_n(&frequencies, 3), 186276)
    }

    #[test]
    fn test_part_2() {
        let mut frequencies: FxHashMap<i32, i32> = FxHashMap::default();
        parse_crates(EXAMPLE_INPUT, &mut frequencies);
        assert_eq!(product_least_n(&frequencies, 3), 193050)
    }
}
