# EdgeSense — Module 01 Firmware (`edgesense-m01-blink`)

Real bare-metal `no_std` Rust project for **ESP32-C3 (`riscv32imc-unknown-none-elf`)** using **`esp-hal` 1.3+**, **`esp-log`**, and **Wokwi**, wired with an external red LED + 330 Ω resistor on **GPIO 10**.

## 1. One-Time Toolchain Setup (macOS)

```bash
# Install Rust if not already installed:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# rust-toolchain.toml pins stable + riscv32imc-unknown-none-elf automatically,
# or add it manually:
rustup target add riscv32imc-unknown-none-elf
```

## 2. Build Both Module 1 Binaries

```bash
cd edgesense_m01_blink

# Safe esp-hal 1.3+ blink (Section 03 & 04)
cargo build --release

# Raw unsafe MMIO blink (Section 02)
cargo build --release --example raw_mmio_blink
```

## 3. Run in Wokwi

- **VS Code Wokwi Extension**: Open this folder in VS Code, press `Cmd+Shift+P` → `Wokwi: Start Simulator`. It loads `diagram.json` and `wokwi.toml` automatically, blinks the external red LED on **GPIO 10**, and prints `INFO - EdgeSense LED toggled` in the serial monitor.
- **Browser (`wokwi.com`)**: Create an ESP32-C3 Rust project on `wokwi.com`, paste `diagram.json` and `src/main.rs`, and click Start.

## 4. Captured Compiler Logs (`captured_logs/` & `compile_errors/`)

Captured compiler outputs and standalone error demos are included in `captured_logs/` and `compile_errors/`. To re-capture from this project:

- **Clean release build**: `cargo clean && cargo build --release 2>&1 | tee captured_logs/01_clean_build.txt`
- **Pin-conflict error (`E0382`)**: Uncomment `let _buzzer = ...` in `src/main.rs` and run `cargo check` (uses `_buzzer` so zero extra unused-variable warnings clutter the shot).
