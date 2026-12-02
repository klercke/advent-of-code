use std::fmt::Write as _;
use std::time::{Duration, Instant};
use std::{env, fs, hint::black_box, process};

use aoc2026::days::solvers;
use aoc2026::{DAYS, YEAR, input};

const START: &str = "<!-- PROGRESS:START -->";
const END: &str = "<!-- PROGRESS:END -->";

/// Maximum time spent re-running one part to collect timing samples.
/// If a part's first run takes longer than this, that run's time is used.
const BUDGET: Duration = Duration::from_millis(500);

/// Upper bound on timed runs of one part.
const MAX_RUNS: usize = 101;

struct Run {
    answer: Option<String>,
    time: Duration,
}

fn run(day: u8, part: u8) -> Option<Run> {
    let solve = solvers(day)?[usize::from(part - 1)];
    let input = input(day)?;

    // The first call is slow due to one-time costs (allocations, page faults, cold caches).
    // It supplies the answer but is only reported if the part is too slow to repeat.
    let start = Instant::now();
    let answer = solve(black_box(&input));
    let warmup = start.elapsed();
    if answer.is_none() || warmup >= BUDGET {
        return Some(Run {
            answer,
            time: warmup,
        });
    }

    let mut samples = Vec::with_capacity(MAX_RUNS);
    let deadline = Instant::now() + BUDGET;
    while samples.len() < MAX_RUNS && Instant::now() < deadline {
        let start = Instant::now();
        black_box(solve(black_box(&input)));
        samples.push(start.elapsed());
    }

    // Report the median, ignoring outliers.
    samples.sort_unstable();
    let time = samples.get(samples.len() / 2).copied().unwrap_or(warmup);
    Some(Run { answer, time })
}

fn print_day(day: u8) {
    for part in 1..=2 {
        match run(day, part) {
            None => println!("day {day:>2} part {part}: no input (just new {day})"),
            Some(Run { answer: None, .. }) => println!("day {day:>2} part {part}: not implemented"),
            Some(Run {
                answer: Some(a),
                time,
            }) => println!("day {day:>2} part {part}: {a:<20} {time:>10.2?}"),
        }
    }
}

fn progress() -> String {
    let mut stars = 0;
    let mut total = Duration::ZERO;
    let mut rows = String::new();
    for day in 1..=DAYS {
        let mut cells = Vec::new();
        for part in 1..=2 {
            match run(day, part) {
                Some(Run {
                    answer: Some(_),
                    time,
                }) => {
                    stars += 1;
                    total += time;
                    cells.push(format!("⭐ {time:.2?}"));
                }
                _ => cells.push(String::new()),
            }
        }
        let _ = writeln!(
            rows,
            "| [{day}](https://adventofcode.com/{YEAR}/day/{day}) | {} | {} |",
            cells[0], cells[1]
        );
    }
    let max = usize::from(DAYS) * 2;
    let bar: String = "█".repeat(stars) + &"░".repeat(max - stars);
    format!(
        "`{bar}` **{stars}/{max}** ⭐ in {total:.2?}\n\n| Day | Part 1 | Part 2 |\n|----:|:-------|:-------|\n{rows}"
    )
}

fn update_readme(path: &str) -> Result<(), String> {
    let readme = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let (head, rest) = readme.split_once(START).ok_or("start marker not found")?;
    let (_, tail) = rest.split_once(END).ok_or("end marker not found")?;
    let new = format!("{head}{START}\n{}{END}{tail}", progress());
    if new != readme {
        fs::write(path, new).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(())
}

fn parse_day(s: &str) -> Result<u8, String> {
    s.parse()
        .ok()
        .filter(|d| (1..=DAYS).contains(d))
        .ok_or_else(|| format!("day must be 1-{DAYS}, got {s:?}"))
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["all"] => {
            (1..=DAYS).for_each(print_day);
            Ok(())
        }
        ["readme", path] => update_readme(path),
        [day] => parse_day(day).map(print_day),
        [day, part @ ("1" | "2")] => parse_day(day).and_then(|d| {
            let p = part.parse().expect("matched 1 or 2");
            match run(d, p) {
                Some(Run {
                    answer: Some(a), ..
                }) => {
                    println!("{a}");
                    Ok(())
                }
                Some(_) => Err(format!("day {d} part {p} not implemented")),
                None => Err(format!("no input for day {d}")),
            }
        }),
        _ => Err("usage: aoc2026 <day> [1|2] | all | readme <path>".into()),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        process::exit(1);
    }
}
