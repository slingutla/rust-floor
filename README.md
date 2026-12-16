# Rust on the plant floor

Open **rust-floor.html** in a browser for the 15 lessons, code, answers and links to [Google’s Comprehensive Rust](https://google.github.io/comprehensive-rust/). All examples are original practice exercises using invented data. They run locally and never write to a plant or ERP system. ERP stands for enterprise resource planning.

## Get started

Use [stable Rust with Cargo](https://rust-lang.org/tools/install/) in your terminal. On Windows you can work inside Ubuntu on WSL. From the folder containing Cargo.toml run the following commands.

```bash
cargo run --bin day01
cargo run --bin day02
cargo test
```

Each day is an independent program in src/bin. Edit the corresponding Rust file, save it, and rerun the command. The HTML shows the original examples and their baseline output. Use cargo run to see changes. There are no external crates. The two calls to unwrap on Day 14 assume the local receiver stays alive and the worker finishes normally.

## Study plan

Spend 45 minutes per weekday for three weeks. Allow up to an hour on test and review days. For a two-week plan, complete days 1–5 and 6–10 on weekdays, then days 11–15 during five additional sessions. Revisit each concept after 1, 3 and 7 days. Look up details freely after you have tried from memory.

- Week 1 covers counts, decisions, records and missing readings. Explain missing versus zero to a supervisor.
- Week 2 covers ownership, borrowing, collections and reusable behavior. Group counts for two orders independently.
- Week 3 covers validation, tests, macros, concurrency and reconciliation. Add a test for an ERP quantity greater than the accepted plant count.

Each example assumes quantities refer to the same unit, item, site and time window. A real integration must check those assumptions and handle duplicate events, returns and corrections. The sample rules are teaching choices. No output authorizes inventory or accounting transactions.

## Practice your first contribution

For day 15, add a test to the existing tests module that checks gap(125, 5, 122) returns Ok(-2). Run the tests below. Try a wrong expected value first, read the failure and correct it. Keep just the passing test. Describe what risk it covers and the commands you ran.

```bash
cargo test --bin day15
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

For your first outside contribution, choose a project you actually use. Read its contribution guide, search open and closed issues for duplicates and reproduce a real problem. Ask about scope where appropriate. Make one focused change on a branch, run the project's checks, review your diff and open a pull request when ready. A small documentation correction or missing regression test is a good starting point. Keep synthetic data in public examples.

- [Google course contribution guide](https://github.com/google/comprehensive-rust/blob/main/CONTRIBUTING.md)

A useful pull request explains what you observed, how to reproduce it, what changed and which checks passed. The local exercise is a rehearsal. No pull request has been submitted.
