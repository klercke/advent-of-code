pub fn part1(_input: &str) -> Option<u64> {
    None
}

pub fn part2(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::example;

    const DAY: u8 = 12;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&example(DAY, 1)), None);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&example(DAY, 2)), None);
    }
}
