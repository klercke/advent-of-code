# advent-of-code

This repository holds my solutions to [Advent of Code](https://adventofcode.com/).

## Years

| Year | Language | Progress |
|------|----------|----------|
| 2021 | Python   | Days 1-3 |
| 2023 | Rust     | Day 1 |
| 2026 | Rust     | See below |

## 2026

<!-- PROGRESS:START -->
`██████░░░░░░░░░░░░░░░░░░` **6/24** ⭐ in 12.22ms

| Day | Part 1 | Part 2 |
|----:|:-------|:-------|
| [1](https://adventofcode.com/2026/day/1) | ⭐ 52.90µs | ⭐ 52.58µs |
| [2](https://adventofcode.com/2026/day/2) | ⭐ 3.08µs | ⭐ 5.16µs |
| [3](https://adventofcode.com/2026/day/3) | ⭐ 338.63µs | ⭐ 11.77ms |
| [4](https://adventofcode.com/2026/day/4) |  |  |
| [5](https://adventofcode.com/2026/day/5) |  |  |
| [6](https://adventofcode.com/2026/day/6) |  |  |
| [7](https://adventofcode.com/2026/day/7) |  |  |
| [8](https://adventofcode.com/2026/day/8) |  |  |
| [9](https://adventofcode.com/2026/day/9) |  |  |
| [10](https://adventofcode.com/2026/day/10) |  |  |
| [11](https://adventofcode.com/2026/day/11) |  |  |
| [12](https://adventofcode.com/2026/day/12) |  |  |
<!-- PROGRESS:END -->

My goal for 2026 is to complete every challenge by the end of December, written in production-quality idiomatic Rust.

## Running

Requires Nix with flakes.
With direnv, `cd` in and the shell loads via my `.envrc` file:

```sh
use flake .#default
```

Without direnv:

```sh
nix develop
```

Put your AoC session cookie in `~/.adventofcode.session`, then:

| Command | Does |
|---------|------|
| `just new 7` | Scaffold day 7 and download its input |
| `just test 7` | Run day 7 against the example |
| `just run 7` | Run both parts against the real input |
| `just submit 7 1` | Submit part 1 |

## Inputs

Per the [AoC team's request](https://adventofcode.com/about#faq_copying), official examples and inputs are not included in this repo and must be obtained from the AoC website.

## License

[GPL-3.0](./LICENSE)
