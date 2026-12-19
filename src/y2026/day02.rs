use std::collections::HashMap;

use elfcode::prelude::*;

pub struct Day02;

impl Solution for Day02 {
    type Input<'a> = Vec<&'a str>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        Ok(raw.lines().collect())
    }

    fn part1(input: &Self::Input<'_>) -> Result<impl Answer> {
        const PATTERN: &[u8] = b"roygbv";
        let mut index: usize = 0;
        let mut total_distance: usize = 0;

        for character in input.first().unwrap().bytes() {
            let start = index;

            index += 1;

            while PATTERN[index % 6] != character {
                index += 1;
            }

            total_distance += index - start;
        }

        Ok(total_distance)
    }

    fn part2(input: &Self::Input<'_>) -> Result<impl Answer> {
        const PATTERN: &[u8] = b"rvbgyo";
        let mut frequencies: HashMap<u8, usize> = HashMap::with_capacity(6);

        for character in input.first().unwrap().bytes() {
            *frequencies.entry(character).or_default() += 1;
        }

        let mut total = 0usize;
        let mut walk = 6usize;

        for instruction in PATTERN {
            if let Some(frequency) = frequencies.get(instruction) {
                total += walk + (frequency - 1) * 6;
                walk = 5;
            } else {
                walk -= 1;
            }
        }

        Ok(total)
    }
}
