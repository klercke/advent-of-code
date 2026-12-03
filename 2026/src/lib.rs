pub mod days;

use std::fs;
use std::path::PathBuf;

pub const YEAR: u16 = 2026;
pub const DAYS: u8 = 12;

fn data_path(dir: &str, file: &str) -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), dir, file].iter().collect()
}

/// Real puzzle input from `inputs/<day>.txt` if it has been downloaded.
pub fn input(day: u8) -> Option<String> {
    fs::read_to_string(data_path("inputs", &format!("{day}.txt"))).ok()
}

/// Example input for tests: `examples/<day>-<part>.txt` if present, else `examples/<day>.txt`.
///
/// # Panics
/// If neither file exists with content, since a test without its example is meaningless.
pub fn example(day: u8, part: u8) -> String {
    [format!("{day}-{part}.txt"), format!("{day}.txt")]
        .iter()
        .find_map(|f| read_nonempty("examples", f))
        .unwrap_or_else(|| {
            panic!("missing or empty examples/{day}.txt; paste the example from the puzzle")
        })
}

/// One of several examples for a part: `examples/<day>-<part>-<n>.txt`.
///
/// # Panics
/// If the file is missing or empty.
pub fn example_n(day: u8, part: u8, n: u8) -> String {
    let file = format!("{day}-{part}-{n}.txt");
    read_nonempty("examples", &file).unwrap_or_else(|| {
        panic!("missing or empty examples/{file}; paste the example from the puzzle")
    })
}

/// Reads a file, treating whitespace-only content the same as a missing file.
fn read_nonempty(dir: &str, file: &str) -> Option<String> {
    fs::read_to_string(data_path(dir, file))
        .ok()
        .filter(|s| !s.trim().is_empty())
}

/// Every integer in a string, including negatives.
pub fn ints(s: &str) -> impl Iterator<Item = i64> + '_ {
    s.split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter_map(|t| t.parse().ok())
}

/// Row-major grid of bytes, parsed from lines of equal length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<u8>,
}

impl Grid {
    pub fn parse(s: &str) -> Self {
        let lines: Vec<&[u8]> = s.lines().map(str::as_bytes).collect();
        Self {
            width: lines.first().map_or(0, |l| l.len()),
            height: lines.len(),
            cells: lines.concat(),
        }
    }

    pub fn get(&self, x: i64, y: i64) -> Option<u8> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        (x < self.width && y < self.height).then(|| self.cells[y * self.width + x])
    }

    #[expect(
        clippy::cast_possible_wrap,
        reason = "Grid dimensions never approach i64::MAX."
    )]
    pub fn find(&self, b: u8) -> Option<(i64, i64)> {
        let i = self.cells.iter().position(|&c| c == b)?;
        Some(((i % self.width) as i64, (i / self.width) as i64))
    }

    #[expect(
        clippy::cast_possible_wrap,
        reason = "Grid dimensions never approach i64::MAX."
    )]
    pub fn coords(&self) -> impl Iterator<Item = (i64, i64)> + '_ {
        (0..self.height as i64).flat_map(move |y| (0..self.width as i64).map(move |x| (x, y)))
    }
    /// Width and height as `i64`, matching the coordinate type used by `get`.
    #[expect(
        clippy::cast_possible_wrap,
        reason = "Grid dimensions never approach i64::MAX."
    )]
    pub const fn dims(&self) -> (i64, i64) {
        (self.width as i64, self.height as i64)
    }
}

pub const DIRS4: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
pub const DIRS8: [(i64, i64); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_handles_negatives_and_junk() {
        assert_eq!(ints("p=0,-4 v=3,12").collect::<Vec<_>>(), [0, -4, 3, 12]);
    }

    #[test]
    fn grid_bounds() {
        let g = Grid::parse("ab\ncd\n");
        assert_eq!((g.width, g.height), (2, 2));
        assert_eq!(g.get(1, 1), Some(b'd'));
        assert_eq!(g.get(-1, 0), None);
        assert_eq!(g.get(2, 0), None);
        assert_eq!(g.find(b'c'), Some((0, 1)));
    }
}
