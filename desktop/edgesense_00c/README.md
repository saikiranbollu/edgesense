# EdgeSense — Module 00C (`edgesense_00c`)

Runnable desktop companion project for **Module 00C: Rust Foundations — `Result`, Traits & Cargo**.

## Run & Test

```bash
cd edgesense_00c
cargo test
cargo run
```

## Capture Real `E0277` Compiler Error for `MockTerminal`

```bash
mkdir -p captured_logs
rustc --crate-type bin compile_errors/01_e0277_question_mark_in_main.rs --emit=metadata -o /tmp/e0277.rmeta 2>&1 | tee captured_logs/01_e0277_question_mark.txt || true
```
