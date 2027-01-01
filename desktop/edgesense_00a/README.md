# EdgeSense — Module 00A (`edgesense_00a`)

Runnable desktop companion project for **Module 00A: Rust Foundations — Ownership & Borrowing**.

## Run & Test

```bash
cd edgesense_00a
cargo run
cargo test
cargo run --example 01_copy_vs_move
```

## Capture Real Compiler Errors for `MockTerminal`

Each file in `compile_errors/` reproduces an exact compiler error discussed in `module_00a_script.md` with zero extra unused-variable warnings:

```bash
mkdir -p captured_logs
rustc --crate-type bin compile_errors/01_immutable_assign.rs --emit=metadata 2>&1 | tee captured_logs/01_e0384_immutable.txt
rustc --crate-type bin compile_errors/02_e0382_moved_value.rs --emit=metadata 2>&1 | tee captured_logs/02_e0382_moved_value.txt
rustc --crate-type bin compile_errors/03_e0502_mutable_borrow_conflict.rs --emit=metadata 2>&1 | tee captured_logs/03_e0502_borrow_conflict.txt
```

## The same bug in C++

`cpp_comparison/dangling.cpp` is the opening example of the video. It compiles without a warning and prints memory that was already given back, so the number is different on each machine and run. `compile_errors/03_e0502_mutable_borrow_conflict.rs` makes the same mistake in Rust and does not compile.

```bash
c++ -std=c++17 -Wall -Wextra cpp_comparison/dangling.cpp -o /tmp/sensor && /tmp/sensor
```
