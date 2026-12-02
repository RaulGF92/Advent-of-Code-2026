# 🎄 Advent of Code 2016 🎁

Welcome, traveler, to my little corner of the North Pole! 🎅❄️

This repository holds my solutions to the [Advent of Code 2016](https://adventofcode.com/2016) puzzles. Each day the Elves need help saving Christmas, and each puzzle hides a small story, a tricky input, and a star waiting at the end. ⭐

## ✨ Human made

Every solution here was written by hand, one puzzle at a time, with a warm drink nearby and a lot of head-scratching along the way. No magic shortcuts, just curiosity, trial and error, and the joy of finally seeing the right answer appear. 🍪☕

## 🦀 Rust made

All of it is written in [Rust](https://www.rust-lang.org/), using Cargo as the build tool. Rust keeps the sleigh running safely and fast. 🛷

## 📁 Project structure

Each day lives in its own folder at the root of the project, with its puzzle statement and input next to the code:

```
adventCode-2016/
├── Cargo.toml
├── day_1/
│   ├── day_1.rs      # Solution for day 1
│   ├── ids.txt       # Puzzle input
│   └── problem.md    # Puzzle statement
├── day_2/
│   ├── day_2.rs      # Solution for day 2
│   ├── input.txt     # Puzzle input
│   └── problem.md    # Puzzle statement
└── src/
    └── main.rs       # Entry point that runs every day
```

## 🚀 Running it

Make sure you have Rust installed, then from the project root run:

```bash
cargo run
```

You will get the answers for both parts of every solved day:

```
[Day 1 - part one] The answer is 294403265
[Day 1 - part two] The answer is 27766011
[Day 2  - part one ] The answer is 3773
[Day 2  - part two ] The answer is 6151
```

To run the tests:

```bash
cargo test
```

## ➕ Adding a new day

1. Create a `day_N/` folder at the root with `day_N.rs`, the input file, and the puzzle statement.
2. Add a module line in `src/main.rs`:
   ```rust
   #[path = "../day_N/day_N.rs"]
   mod day_N;
   ```
3. Call the solver from `main()`.

## 🎁 Happy holidays

May your code compile on the first try, your tests stay green, and your puzzle inputs never have off-by-one errors. Merry Christmas and happy hacking! 🎄⭐🦀
