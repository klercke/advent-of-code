use crate::ints;
use std::collections::HashMap;

/// Takes an input string containing ids and returns a `Vec` of (id, frequency) sorted by frequency
/// then id in ascending order.
fn unique_freq(input: &str) -> Vec<(i64, i32)> {
    // Build an `Iterator` of all integers in the input file as `i64`s
    let input_ints = ints(input);

    // Build a `HashMap` of (id, frequency)
    let mut ids_count = HashMap::new();
    for id in input_ints {
        *ids_count.entry(id).or_insert(0) += 1;
    }

    // Sort the ids by frequency (ascending), breaking ties by id (also ascending)
    let mut ids_freq: Vec<(i64, i32)> = ids_count.into_iter().collect();
    ids_freq.sort_by_key(|k| (k.1, k.0));

    ids_freq
}

pub fn part1(input: &str) -> Option<i64> {
    let ids_freq = unique_freq(input);

    // Sorted ascending by frequency, so the last 3 items will be the most common
    // Step-by-step:
    // last_chunk::<3>() -> returns a reference to an array (fixed-size, known at compile time) of the last 3 (id,
    //  freq) pairs
    // ? -> Returns `None` if the previous step gives `None`
    // .iter() -> Converts the array reference into an `Iterator`
    // .map(|id_freq| id_freq.0) -> Strips all of the frequencies out of the array, giving just the
    //  ids
    let top_3_ids = ids_freq.last_chunk::<3>()?.iter().map(|id_freq| id_freq.0);

    Some(top_3_ids.product())
}

pub fn part2(input: &str) -> Option<i64> {
    let ids_freq = unique_freq(input);

    // Sorted ascending by frequency, so the first 3 items will be the least common
    let bottom_3_ids = ids_freq.first_chunk::<3>()?.iter().map(|id_freq| id_freq.0);

    Some(bottom_3_ids.product())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::example;

    const DAY: u8 = 1;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&example(DAY, 1)), Some(186_276));
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&example(DAY, 2)), Some(193_050));
    }
}
