# sudoku-gen

## Overview
`sudoku-gen` is a command-line tool for generating Sudoku puzzles. It allows users to create puzzles with customizable difficulty, format output in various ways, and generate large batches efficiently. This project is implemented in Rust, ensuring fast and reliable puzzle generation.

## Features
- Generate Sudoku puzzles with a specified number of clues.
- Control the number of puzzles generated in a single run.
- Output puzzles in human-readable text or JSON lines format.
- Seedable random number generation for reproducible puzzles.
- Efficient batch generation suitable for large datasets.
- Simple and intuitive CLI interface.

## Requirements
- Rust programming language (version 1.60 or higher recommended)
- Compatible with Linux, macOS, and Windows

## Installation

### Install Rust
If you don't have Rust installed, follow these steps:

1. Go to [https://rustup.rs/](https://rustup.rs/) and follow the installation instructions for your platform.
2. After installation, verify by running:
   ```
   rustc --version
   ```
   You should see the Rust compiler version printed.

### Build the Project
1. Clone the repository:
   ```
   git clone https://github.com/yourusername/sudoku-gen.git
   cd sudoku-gen
   ```
2. Build the project in release mode for best performance:
   ```
   cargo build --release
   ```
3. The executable will be located at `target/release/sudoku-gen`.

## Usage

Run the executable from the command line:

```
./sudoku-gen [OPTIONS]
```

### CLI Flags

- `--count <NUMBER>`
  Number of Sudoku puzzles to generate (default: 1).

- `--clues <NUMBER>`
  Number of clues (filled cells) in each puzzle (default: 30).

- `--format <FORMAT>`
  Output format: `text` (default) or `jsonl`.

- `--jsonl`
  Shortcut to set `--format jsonl`.

- `--seed <NUMBER>`
  Seed for the random number generator to produce reproducible puzzles.

## Examples

Generate a single puzzle with default clues (30) and output in text format:

```
./sudoku-gen
```

Generate 5 puzzles with 25 clues each:

```
./sudoku-gen --count 5 --clues 25
```

Generate 10 puzzles and output them as JSON lines:

```
./sudoku-gen --count 10 --jsonl
```

Generate a puzzle with a specific seed for reproducibility:

```
./sudoku-gen --seed 12345
```

## Development Notes

- For best performance, always build with the `--release` flag.
- Use the `jsonl` format when generating large batches to simplify parsing and reduce memory usage.
- The project is written in Rust for safety and speed; contributions are welcome.
- To run tests:
  ```
  cargo test
  ```
- To format code:
  ```
  cargo fmt
  ```
