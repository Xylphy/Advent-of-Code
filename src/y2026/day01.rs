use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use elfcode::prelude::*;

pub struct Day01;

impl Solution for Day01 {
    type Input<'a> = Vec<&'a str>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        Ok(raw.lines().collect())
    }

    fn part1(input: &Self::Input<'_>) -> Result<impl Answer> {
        let frequency = input
            .iter()
            .map(|line| {
                line.parse::<u64>()
                    .unwrap_or_else(|_| panic!("Failed to parse line: {line}"))
            })
            .fold(HashMap::<u64, u64>::new(), |mut map, item| {
                *map.entry(item).or_default() += 1;
                map
            });

        let mut heap: BinaryHeap<Reverse<(&u64, &u64)>> = BinaryHeap::new();
        for (integer, count) in &frequency {
            if heap.len() < 3 {
                heap.push(Reverse((count, integer)));
            } else if let Some(Reverse((min_count, _))) = heap.peek()
                && &count > min_count
            {
                heap.pop();
                heap.push(Reverse((count, integer)));
            }
        }

        Ok(heap
            .drain()
            .map(|Reverse((_, integer))| *integer)
            .product::<u64>())
    }

    fn part2(input: &Self::Input<'_>) -> Result<impl Answer> {
        let frequency = input
            .iter()
            .map(|line| {
                line.parse::<u64>()
                    .unwrap_or_else(|_| panic!("Failed to parse line: {line}"))
            })
            .fold(HashMap::<u64, u64>::new(), |mut map, item| {
                *map.entry(item).or_default() += 1;
                map
            });

        let mut heap: BinaryHeap<(&u64, &u64)> = BinaryHeap::new();
        for (integer, count) in &frequency {
            if heap.len() < 3 {
                heap.push((count, integer));
            } else if let Some((min_count, _)) = heap.peek()
                && &count < min_count
            {
                heap.pop();
                heap.push((count, integer));
            }
        }

        Ok(heap.drain().map(|(_, integer)| *integer).product::<u64>())
    }
}
