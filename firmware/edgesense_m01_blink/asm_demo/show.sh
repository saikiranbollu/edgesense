#!/bin/sh
# Builds pulse.rs with optimization for the ESP32-C3 and prints the machine code.
cd "$(dirname "$0")" || exit 1
rustc --edition 2024 --crate-type lib -O \
  --target riscv32imc-unknown-none-elf \
  --emit asm=- pulse.rs | grep -v '^[[:space:]]*\.'
