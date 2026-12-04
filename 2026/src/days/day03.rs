use crate::Grid;
use std::ops::Add;

const TREE_SYMBOL: u8 = b'#';

/// Represents a single point on a `Grid` (or a vector on that grid)
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

/// Allows easy conversion of `Grid` coords to a `Point`
impl From<(i64, i64)> for Point {
    fn from((x, y): (i64, i64)) -> Self {
        Self { x, y }
    }
}

/// Allow adding two points together (in which case, the second point is acting as a vector)
impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Point {
    /// Takes a vector and rotates it by 90 degrees, returning the new vector
    fn rotate_90(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }
}

/// Given a point and a `Grid`, checks to see if that point is a tree
fn is_tree(map: &Grid, coords: Point) -> bool {
    matches!(map.get(coords.x, coords.y), Some(TREE_SYMBOL))
}

/// Given 4 points and a `Grid`, checks to see if all four points are trees
fn is_tree_square(map: &Grid, points: [Point; 4]) -> bool {
    points.into_iter().all(|p| is_tree(map, p))
}

/// Given a `Grid` and coordinates, tries to find any squares where `coords` is the northernmost (or
/// northwesternmost if two corners tie) corner.
fn num_squares_from(map: &Grid, coords: Point, include_tilted: bool) -> i64 {
    let mut num_squares = 0;

    // Set the search bounds
    let (width, height) = map.dims();
    let dx_end = width - coords.x;
    let dy_end = if include_tilted { height - coords.y } else { 1 };

    // Search for any potential square within the grid
    for dx in 1..dx_end {
        for dy in 0..dy_end {
            // The edge vector
            let v = Point { x: dx, y: dy };
            // The next edge vector
            let w = v.rotate_90();

            let p1 = coords + v;
            let p2 = coords + w;
            let p3 = coords + v + w;

            // We already know `coords` is a tree.
            // Passing it in last lets `is_tree_square()` fail faster.
            if is_tree_square(map, [p1, p2, p3, coords]) {
                num_squares += 1;
            }
        }
    }

    num_squares
}

fn solve(input: &str, include_tilted: bool) -> i64 {
    let map = Grid::parse(input);

    map.coords()
        .map(Point::from)
        .filter(|&coords| is_tree(&map, coords))
        .map(|coords| num_squares_from(&map, coords, include_tilted))
        .sum()
}

pub fn part1(input: &str) -> Option<i64> {
    Some(solve(input, false))
}

pub fn part2(input: &str) -> Option<i64> {
    Some(solve(input, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::example_n;

    const DAY: u8 = 3;

    #[test]
    fn part1_example_1() {
        assert_eq!(part1(&example_n(DAY, 1, 1)), Some(1));
    }

    #[test]
    fn part1_example_2() {
        assert_eq!(part1(&example_n(DAY, 1, 2)), Some(1));
    }

    #[test]
    fn part1_example_3() {
        assert_eq!(part1(&example_n(DAY, 1, 3)), Some(1));
    }

    #[test]
    fn part1_example_4() {
        assert_eq!(part1(&example_n(DAY, 1, 4)), Some(1));
    }

    #[test]
    fn part1_example_5() {
        assert_eq!(part1(&example_n(DAY, 1, 5)), Some(2));
    }

    #[test]
    fn part1_example_6() {
        assert_eq!(part1(&example_n(DAY, 1, 6)), Some(2));
    }

    #[test]
    fn part1_example_7() {
        assert_eq!(part1(&example_n(DAY, 1, 7)), Some(2));
    }

    #[test]
    fn part1_example_8() {
        assert_eq!(part1(&example_n(DAY, 1, 8)), Some(2));
    }

    #[test]
    fn part1_example_9() {
        assert_eq!(part1(&example_n(DAY, 1, 9)), Some(5));
    }

    #[test]
    fn part1_example_10() {
        assert_eq!(part1(&example_n(DAY, 1, 10)), Some(30));
    }

    #[test]
    fn four_rotates_equals_original() {
        let p = Point { x: 1, y: 2 };
        assert_eq!(p, p.rotate_90().rotate_90().rotate_90().rotate_90());
    }

    #[test]
    fn part2_example_1() {
        assert_eq!(part2(&example_n(DAY, 2, 1)), Some(1));
    }

    #[test]
    fn part2_example_2() {
        assert_eq!(part2(&example_n(DAY, 2, 2)), Some(1));
    }

    #[test]
    fn part2_example_3() {
        assert_eq!(part2(&example_n(DAY, 2, 3)), Some(1));
    }

    #[test]
    fn part2_example_4() {
        assert_eq!(part2(&example_n(DAY, 2, 4)), Some(1));
    }

    #[test]
    fn part2_example_5() {
        assert_eq!(part2(&example_n(DAY, 2, 5)), Some(6));
    }

    #[test]
    fn part2_example_6() {
        assert_eq!(part2(&example_n(DAY, 2, 6)), Some(6));
    }

    #[test]
    fn part2_example_7() {
        assert_eq!(part2(&example_n(DAY, 2, 7)), Some(5));
    }

    #[test]
    fn part2_example_8() {
        assert_eq!(part2(&example_n(DAY, 2, 8)), Some(196));
    }
}
