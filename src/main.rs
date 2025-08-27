use clap::Parser;
use rand::seq::SliceRandom;
use rand::{rngs::StdRng, SeedableRng};
use serde::Serialize;
use std::time::Instant;

/// Simple Sudoku generator with uniqueness check (9x9).
/// Strategy:
/// 1) Generate a complete valid grid by randomized backtracking.
/// 2) Remove clues while preserving uniqueness (stop when target clue count reached).
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Number of puzzles to generate
    #[arg(short, long, default_value_t = 1)]
    count: usize,

    /// Target number of clues to KEEP (typically 22..35 produce medium/hard)
    #[arg(short = 'k', long, default_value_t = 30)]
    clues: usize,

    /// Output format: json | plain
    #[arg(short, long, default_value = "json")]
    format: String,

    /// Output JSON Lines (one JSON object per line). Overrides --format
    #[arg(long)]
    jsonl: bool,

    /// Seed for reproducible generation (optional)
    #[arg(long)]
    seed: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
struct Puzzle {
    /// 81-length array row-major; 0 == empty
    puzzle: Vec<u8>,
    /// 81-length solution
    solution: Vec<u8>,
    /// number of clues left in puzzle
    clues: usize,
}

fn main() {
    let args = Args::parse();
    let mut rng: StdRng = match args.seed {
        Some(s) => StdRng::seed_from_u64(s),
        None => StdRng::from_entropy(),
    };

    let start = Instant::now();

    let mut puzzles = Vec::with_capacity(args.count);
    for _ in 0..args.count {
        let solution = gen_full_solution(&mut rng)
            .expect("failed to generate a full solution");
        let puzzle = carve_uniquely(solution, args.clues, &mut rng);
        puzzles.push(puzzle);
    }

    if args.jsonl {
        // JSON Lines: one compact JSON object per line
        for p in &puzzles {
            println!("{}", serde_json::to_string(&p).unwrap());
        }
    } else {
        match args.format.as_str() {
            "json" => {
                println!("{}", serde_json::to_string_pretty(&puzzles).unwrap());
            }
            "plain" => {
                for (i, p) in puzzles.iter().enumerate() {
                    println!("=== Puzzle #{i} (clues: {}) ===", p.clues);
                    print_grid(&p.puzzle);
                    println!("--- Solution ---");
                    print_grid(&p.solution);
                    println!();
                }
            }
            other => eprintln!("unknown format: {other} (use json|plain)"),
        }
    }

    let elapsed = start.elapsed();
    eprintln!("Generated {} puzzles with target {} clues in {:.4?}.", args.count, args.clues, elapsed);
}

/// Generate a completed 9x9 solution via randomized backtracking.
fn gen_full_solution(rng: &mut StdRng) -> Option<[u8; 81]> {
    let mut grid = [0u8; 81];
    if fill_cell(0, &mut grid, rng) { Some(grid) } else { None }
}

fn fill_cell(idx: usize, grid: &mut [u8; 81], rng: &mut StdRng) -> bool {
    if idx == 81 { return true; }
    if grid[idx] != 0 { return fill_cell(idx + 1, grid, rng); }

    let mut nums: [u8; 9] = [1,2,3,4,5,6,7,8,9];
    nums.shuffle(rng);

    for &n in &nums {
        if is_safe(idx, n, grid) {
            grid[idx] = n;
            if fill_cell(idx + 1, grid, rng) { return true; }
            grid[idx] = 0;
        }
    }
    false
}

/// Remove values while maintaining uniqueness. Stop once we hit target clues.
fn carve_uniquely(solution: [u8; 81], target_clues: usize, rng: &mut StdRng) -> Puzzle {
    // start from solution, then blank out cells
    let mut puzzle = solution;
    // all indices 0..80 shuffled
    let mut order: Vec<usize> = (0..81).collect();
    order.shuffle(rng);

    // how many clues remain
    let mut clues = 81;

    for idx in order {
        if clues <= target_clues { break; }
        let backup = puzzle[idx];
        puzzle[idx] = 0;

        // Check uniqueness by counting solutions (stop at 2).
        if count_solutions(puzzle) != 1 {
            // not unique; revert removal
            puzzle[idx] = backup;
        } else {
            clues -= 1;
        }
    }

    Puzzle { puzzle: puzzle.to_vec(), solution: solution.to_vec(), clues }
}

/// Count number of solutions up to 2 (1 => unique, >=2 => multiple).
fn count_solutions(mut grid: [u8; 81]) -> u8 {
    fn backtrack(idx: usize, grid: &mut [u8; 81], found: &mut u8) {
        if *found >= 2 { return; } // early exit
        if idx == 81 {
            *found += 1;
            return;
        }
        if grid[idx] != 0 {
            backtrack(idx + 1, grid, found);
            return;
        }
        for n in 1u8..=9 {
            if is_safe(idx, n, grid) {
                grid[idx] = n;
                backtrack(idx + 1, grid, found);
                grid[idx] = 0;
                if *found >= 2 { return; }
            }
        }
    }
    let mut found = 0u8;
    backtrack(0, &mut grid, &mut found);
    found
}

/// Check row/col/box constraints for placing `n` at `idx`.
fn is_safe(idx: usize, n: u8, grid: &[u8; 81]) -> bool {
    let r = idx / 9;
    let c = idx % 9;

    // row
    for x in 0..9 {
        if grid[r*9 + x] == n { return false; }
    }
    // col
    for y in 0..9 {
        if grid[y*9 + c] == n { return false; }
    }
    // box
    let br = (r / 3) * 3;
    let bc = (c / 3) * 3;
    for yy in br..br+3 {
        for xx in bc..bc+3 {
            if grid[yy*9 + xx] == n { return false; }
        }
    }
    true
}

fn print_grid(cells: &[u8]) {
    for r in 0..9 {
        for c in 0..9 {
            let v = cells[r*9 + c];
            if v == 0 { print!(". ") } else { print!("{v} ") }
            if c == 2 || c == 5 { print!("| ") }
        }
        println!();
        if r == 2 || r == 5 { println!("------+-------+------"); }
    }
}
