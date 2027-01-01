# EdgeSense — Module 00B (`edgesense_00b`)

Runnable desktop companion project for **Module 00B: Rust Foundations — Structs, Enums & `match`**.

## Run & Test

```bash
cd edgesense_00b
cargo test
cargo run
```

## Capture Real `E0004` Compiler Error for `MockTerminal`

```bash
mkdir -p captured_logs
rustc --crate-type bin compile_errors/01_e0004_non_exhaustive.rs --emit=metadata -o /tmp/e0004.rmeta 2>&1 | tee captured_logs/01_e0004_non_exhaustive.txt || true
```
