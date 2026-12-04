// Declared outside the macro so rustfmt can find and format each day's file.
pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

/// A solver returns `None` until that part is implemented.
pub type Solver = fn(&str) -> Option<String>;

macro_rules! days {
    ($($n:literal => $m:ident),* $(,)?) => {
        pub fn solvers(day: u8) -> Option<[Solver; 2]> {
            match day {
                $($n => Some([
                    |i| $m::part1(i).map(|a| a.to_string()),
                    |i| $m::part2(i).map(|a| a.to_string()),
                ]),)*
                _ => None,
            }
        }
    };
}

days! {
    1 => day01,
    2 => day02,
    3 => day03,
    4 => day04,
    5 => day05,
    6 => day06,
    7 => day07,
    8 => day08,
    9 => day09,
    10 => day10,
    11 => day11,
    12 => day12,
}
