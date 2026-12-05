# 🎄 Advent of Code (Rust) — `elfcode`

My solutions for [Advent of Code](https://adventofcode.com), written in Rust and powered by the **`elfcode`** framework.

`elfcode` is designed to keep the boilerplate out of the way: it handles fetching puzzle inputs, running and timing your code, checking answers locally, and even submitting them to the Advent of Code website.

---

## 📦 Prerequisites

- **Rust** (stable toolchain is fine)
- **`cargo-elfcode`** – the command-line companion. Install it once globally:

```bash
cargo install cargo-elfcode
```

---

## 🚀 Project Setup

The entire project (all years) lives in a single crate.

### 1. Create the crate

```bash
cargo new advent-of-code
cd advent-of-code
```

### 2. Add dependencies

```bash
cargo add elfcode
cargo add --build elfcode-build
```

### 3. Add `build.rs`

Create a `build.rs` file next to `Cargo.toml`:

```rust
fn main() {
    elfcode_build::generate();
}
```

This scans `src/y{YYYY}/day{DD}.rs` files and generates the required modules and example tests automatically.

### 4. Set up `src/main.rs`

Replace the contents of `src/main.rs` with a single line:

```rust
elfcode::main!();
```

---

## 🔐 Logging In (Session Cookie)

`elfcode` needs your Advent of Code **session cookie** to fetch puzzle inputs and submit answers. 

```bash
cargo elfcode login <session-cookie>
```

> **How to find your session cookie**
> 1. Log in to [adventofcode.com](https://adventofcode.com).
> 2. Open your browser’s Developer Tools.
> 3. Go to the **Application / Storage → Cookies** section for `adventofcode.com`.
> 4. Copy the value of the `session` cookie.

You only need to do this once per environment.

---

## 🧩 Solving a Day

### Scaffold a new day

```bash
cargo elfcode scaffold <DAY>
# Example: cargo elfcode scaffold 3
```

This creates four files (existing files are **never overwritten**):

| File | Purpose |
|---|---|
| `src/y2026/day03.rs` | The solution – both parts initially unsolved |
| `data/2026/03/examples.toml` | Example inputs & expected answers (from the puzzle text) |
| `data/2026/03/puzzle.md` | The puzzle description as Markdown |
| `data/2026/03/input.txt` | Your personal puzzle input |

> Before a puzzle unlocks (midnight US Eastern), only the first two files are created. Running the day later will download the input.

### Implement the `Solution` trait

Each day is a type named `Day{DD}` that implements `Solution`:

```rust
use elfcode::prelude::*;

pub struct Day03;

impl Solution for Day03 {
    type Input<'a> = Vec<&'a str>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        Ok(raw.lines().collect())
    }

    fn part1(input: &Self::Input<'_>) -> Result<impl Answer> {
        Ok(input.len())
    }

    fn part2(_input: &Self::Input<'_>) -> Result<impl Answer> {
        Ok(Unsolved)
    }
}
```


---

## 🏃 Running & Testing

### Run a day

```bash
cargo elfcode run <DAY>
# Examples:
cargo elfcode run 3
cargo elfcode run 3 --year 2024   # work on a previous year
cargo elfcode run 3 --part 2      # run only part 2
cargo elfcode run 3 --debug       # unoptimized build (timings unreliable)
```

**Default behaviour**
- Runs **both parts** using a **release build**.
- Parse time is shown separately from each part’s execution time.
- Without `--year`, the **latest event** is used (this year’s from Dec 1; last year’s before that).

### Submit an answer

```bash
cargo elfcode run 3 --submit 1
```

`elfcode` performs **local checks** before sending anything, preventing obviously wrong answers from being submitted. It also updates `puzzle.md` with the next part when a submission is correct.

### Examples as tests

Copy the examples from the puzzle text into `data/{YYYY}/{DD}/examples.toml`:

```toml
[[example]]
input = '''
1
2
3
4
5
6
'''
part1 = 21
part2 = "abc"
```

Each example becomes **one test per part** it provides an answer for. These tests are generated automatically by `elfcode-build` and can be run with `cargo test`.

---

## 📁 Project Structure

```
advent-of-code/
├── Cargo.toml
├── build.rs
├── src/
│   ├── main.rs          # elfcode::main!();
│   └── y2026/
│       ├── day01.rs
│       ├── day02.rs
│       └── day03.rs
└── data/
    └── 2026/
        ├── 01/
        │   ├── examples.toml
        │   ├── puzzle.md
        │   └── input.txt
        └── 03/
            ├── examples.toml
            ├── puzzle.md
            └── input.txt
```

---

## 💡 Tips

- **Multiple years in one crate** – just use `cargo elfcode scaffold <day>` and pass `--year` when running.
- **Keep inputs private** – `elfcode` stores your session cookie outside the repo, but the `data/` folder contains your personal puzzle inputs. Consider adding `data/**/input.txt` to `.gitignore` if you publish the repository.
- **Release vs debug** – timings are only meaningful in release mode (the default). Use `--debug` only for quick iteration.

---

## 🔗 Resources

- [`elfcode` on crates.io](https://crates.io/crates/elfcode)
- [`elfcode` on GitHub](https://github.com/maartenpeels/elfcode)
- [Advent of Code](https://adventofcode.com)
