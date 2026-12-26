# Advent of Code

Rust solutions to [Advent of Code](https://adventofcode.com) 2025 (days 1-6) and 2026 (days 1-10).
Each day is its own Cargo project.

| Path | Contents |
|---|---|
| `2025/dayNN` | Standalone programs that read `input.txt` from the day's folder |
| `solutions/rust/2026/NN` | Solutions in the [ElfScript Brigade (ESB)](https://github.com/luxedo/esb) layout |

Unfinished: 2025 day 6, 2026 day 2 part 2 and 2026 day 9 part 2.

## Running

Puzzle inputs aren't included, because Advent of Code asks people not to share them. Use your own.

2025, with your input saved as `2025/day01/input.txt`:

```sh
cd 2025/day01 && cargo run --release
```

2026, with your input piped in:

```sh
cd solutions/rust/2026/01 && cargo run --release -- --part 1 < path/to/input.txt
```

ESB keeps its database, inputs and puzzle text in `.cache/`, which is not committed. In a working copy
that has that folder:

```sh
pip install -r requirements.txt
esb run --year 2026 --day 1 --lang rust --part 1
```

<!-- Do not delete - Report start -->
<!-- Do not delete - Report end -->
