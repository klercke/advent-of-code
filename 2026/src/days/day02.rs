use std::cmp::Reverse;

const NUM_COLORS: i64 = 6;

/// Represents a waypoint in the field
#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    /// Maps a character from the input program to its corresponding `Color`
    fn from_short(short: char) -> Option<Self> {
        match short {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            _ => None,
        }
    }

    /// Returns the distance from a Red waypoint to the next waypoint of `self`'s color
    fn distance(self) -> i64 {
        match self {
            Self::Red => NUM_COLORS,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }

    /// Returns the distance from a waypoint of `self`'s color to the next waypoint of an `other`'s
    /// color
    fn distance_to(self, other: Self) -> i64 {
        if self == other {
            // A move from one color to the next position of the same color is always `NUM_COLORS`
            // spaces
            NUM_COLORS
        } else if other.distance() < self.distance() {
            // We have to pass `Red`, so take the distance to the next `Red` space,
            // then from `Red` to the target space
            let distance_to_next_red = Self::Red.distance() - self.distance();
            other.distance() + distance_to_next_red
        } else {
            // We can go straight to the next position.
            // The distance between two spaces is equal to the difference between their distances
            // from the previous `Red`
            other.distance() - self.distance()
        }
    }
}

/// Takes a `program` as a slice of `Color`s and returns the total distance that program would move
/// the robot
fn run_program(program: &[Color]) -> i64 {
    let mut last_instruction = Color::Red;
    let mut total_distance = 0;

    for &instruction in program {
        let distance = last_instruction.distance_to(instruction);

        total_distance += distance;

        last_instruction = instruction;
    }

    total_distance
}

/// Converts the `char` commands in a program to `Color`s
fn parse_program(input: &str) -> Option<Vec<Color>> {
    input.trim().chars().map(Color::from_short).collect()
}

pub fn part1(input: &str) -> Option<i64> {
    let program = parse_program(input)?;

    Some(run_program(&program))
}

pub fn part2(input: &str) -> Option<i64> {
    let mut program = parse_program(input)?;

    // Sort the program into an order such that every instruction moves the robot as far as possible
    program.sort_by_key(|&k| Reverse(k.distance()));

    Some(run_program(&program))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::example_n;

    const DAY: u8 = 2;

    #[test]
    fn part1_example_1() {
        assert_eq!(part1(&example_n(DAY, 1, 1)), Some(16));
    }

    #[test]
    fn part1_example_2() {
        assert_eq!(part1(&example_n(DAY, 1, 2)), Some(11));
    }

    #[test]
    fn part1_example_3() {
        assert_eq!(part1(&example_n(DAY, 1, 3)), Some(30));
    }

    #[test]
    fn part1_example_4() {
        assert_eq!(part1(&example_n(DAY, 1, 4)), Some(35));
    }

    #[test]
    fn part2_example_1() {
        assert_eq!(part2(&example_n(DAY, 2, 1)), Some(32));
    }

    #[test]
    fn part2_example_2() {
        assert_eq!(part2(&example_n(DAY, 2, 2)), Some(33));
    }

    #[test]
    fn part2_example_3() {
        assert_eq!(part2(&example_n(DAY, 2, 3)), Some(55));
    }

    #[test]
    fn part2_example_4() {
        assert_eq!(part2(&example_n(DAY, 2, 4)), Some(103));
    }
}
