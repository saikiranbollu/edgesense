# EdgeSense Module 01: blink without an operating system

`no_std` Rust on the ESP32-C3, with `esp-hal` 1.3 and the Wokwi simulator. A red LED with a 330 ohm resistor sits on GPIO 10.

## Set up once

Install Rust from https://rustup.rs. `rust-toolchain.toml` adds the chip's target by itself.
To simulate from the terminal, install the [Wokwi CLI](https://docs.wokwi.com/wokwi-ci/cli-installation) and set `WOKWI_CLI_TOKEN` ([create a token](https://wokwi.com/dashboard/ci)).

## Build and run

```bash
cargo build --release
wokwi-cli .
```

On a real ESP32-C3-DevKitM-1: `cargo install espflash`, then `cargo run --release`.

## The other programs in this lesson

| What | Command |
|---|---|
| Blink by hand, with raw registers | `cargo build --release --example raw_mmio_blink` |
| The smallest `no_std` program. It can only be checked, not run | `cargo check --example bare` |
| See what the optimizer does without `volatile` | `./asm_demo/show.sh` |
| C: two drivers on one pin, no warning | `cc -Wall -Wextra -c c_comparison/two_drivers.c` |

`compile_errors/` holds two versions of `main.rs` that must not build. Copy one over `src/main.rs` and run `cargo check`:

- `pin_used_twice.rs`: error E0382
- `set_high_on_input.rs`: error E0599

`captured_logs/` shows what the compiler says.
