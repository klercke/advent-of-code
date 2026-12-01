year := "2026"

set working-directory := "2026"

default:
    @just --list

new day:
    mkdir -p inputs examples
    aoc download -y {{year}} -d {{day}} -I -i inputs/{{day}}.txt
    touch examples/{{day}}.txt

read day y=year:
    aoc read -y {{y}} -d {{day}}

test day:
    cargo nextest run "$(printf 'day%02d::' {{day}})"

run day part="":
    cargo run -q --release -- {{day}} {{part}}

all:
    cargo run -q --release -- all

submit day part:
    aoc submit -y {{year}} -d {{day}} {{part}} "$(cargo run -q --release -- {{day}} {{part}})"

fetch-inputs:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p inputs
    for d in $(seq 1 12); do
      [ -f "inputs/$d.txt" ] && continue
      aoc download -y {{year}} -d "$d" -I -i "inputs/$d.txt" || break
    done

readme:
    cargo run -q --release -- readme ../README.md

lint:
  cargo clippy --all-targets -- --deny warnings
