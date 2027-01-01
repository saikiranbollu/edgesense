#!/usr/bin/env bash
set -u

BASE="$(cd "$(dirname "$0")" && pwd)"
export CARGO_TARGET_DIR="$BASE/target"
FAILED=()

echo "Using shared CARGO_TARGET_DIR=$CARGO_TARGET_DIR"
echo "=========================================="
echo "1. Running desktop unit tests (00A–00C + M01–M09)"
echo "=========================================="
for crate in edgesense_00a edgesense_00b edgesense_00c edgesense_host_tests; do
  echo "--- cargo test: desktop/$crate ---"
  if ! (cd "$BASE/desktop/$crate" && cargo test); then
    FAILED+=("TEST:desktop/$crate")
  fi
done

echo ""
echo "=========================================="
echo "2. Building all ESP32-C3 firmware modules (M01–M09)"
echo "=========================================="
for fw in edgesense_m01_blink edgesense_m02_hal edgesense_m03_sensors \
          edgesense_m04_interrupts edgesense_m05_embassy edgesense_m06_oled_dma \
          edgesense_m07_dsp edgesense_m08_tinyml edgesense_m09_wifi_ship; do
  echo "--- cargo build --release: firmware/$fw ---"
  if ! (cd "$BASE/firmware/$fw" && cargo build --release); then
    FAILED+=("BUILD:firmware/$fw")
  fi
done

echo "--- cargo build --release --example raw_mmio_blink: firmware/edgesense_m01_blink ---"
if ! (cd "$BASE/firmware/edgesense_m01_blink" && cargo build --release --example raw_mmio_blink); then
  FAILED+=("BUILD:firmware/edgesense_m01_blink(raw_mmio_blink)")
fi

echo ""
echo "=========================================="
if [ ${#FAILED[@]} -eq 0 ]; then
  echo "ALL 12 MODULES TESTED & BUILT SUCCESSFULLY!"
else
  echo "FAILURES (${#FAILED[@]}):"
  for item in "${FAILED[@]}"; do
    echo "  - $item"
  done
  exit 1
fi
