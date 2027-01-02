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

## More examples from the video

| File | What it shows |
|---|---|
| `c_comparison/bad_line.c` | C turns `BAD_DATA` into 0 and reports a calm motor, without a warning |
| `examples/bad_line.rs` | Rust reads the same line and says what is wrong |
| `examples/error_size.rs` | An error enum takes 1 byte |
| `compile_errors/02_e0609_option_field.rs` | You cannot read a field through an `Option` |

```bash
cc -Wall -Wextra c_comparison/bad_line.c -o /tmp/sensor && /tmp/sensor
cargo run --example bad_line
cargo run --example error_size
```
