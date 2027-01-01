# EdgeSense: learn embedded Rust by building a vibration monitor

Code for the EdgeSense video course on [Systems & Agents](https://www.youtube.com/@SystemsAgents). The course starts with your first line of Rust on a laptop and ends with a small anomaly detector running on an ESP32-C3.

You don't need Rust experience to start. You don't need a board either: modules 00A to 00C run on your computer, and the firmware modules are set up for the [Wokwi](https://wokwi.com) simulator.

## Modules

### Part 1: Rust foundations (`desktop/`)

| Module | Folder | What you learn |
|---|---|---|
| 00A | [`edgesense_00a`](desktop/edgesense_00a) | Variables, stack and heap, ownership, borrowing |
| 00B | [`edgesense_00b`](desktop/edgesense_00b) | Structs, enums that carry data, exhaustive `match` |
| 00C | [`edgesense_00c`](desktop/edgesense_00c) | `Option`, `Result`, `?`, traits and generics |

### Part 2: ESP32-C3 firmware (`firmware/`)

| Module | Folder | What you build |
|---|---|---|
| 01 | [`edgesense_m01_blink`](firmware/edgesense_m01_blink) | A `no_std` LED blink, with `esp-hal` and with raw registers |
| 02 | [`edgesense_m02_hal`](firmware/edgesense_m02_hal) | Button input and a reusable driver on `embedded-hal` 1.0 |
| 03 | [`edgesense_m03_sensors`](firmware/edgesense_m03_sensors) | MPU6050 accelerometer over I2C, plus an SPI bus |
| 04 | [`edgesense_m04_interrupts`](firmware/edgesense_m04_interrupts) | GPIO interrupts, critical sections and a ring buffer |
| 05 | [`edgesense_m05_embassy`](firmware/edgesense_m05_embassy) | Async tasks, channels and signals with Embassy |
| 06 | [`edgesense_m06_oled_dma`](firmware/edgesense_m06_oled_dma) | A live meter on an SSD1306 OLED, and SPI with DMA |
| 07 | [`edgesense_m07_dsp`](firmware/edgesense_m07_dsp) | Integer-only filtering, RMS and crest factor |
| 08 | [`edgesense_m08_tinyml`](firmware/edgesense_m08_tinyml) | A tiny `int8` neural network that classifies faults |
| 09 | [`edgesense_m09_wifi_ship`](firmware/edgesense_m09_wifi_ship) | DSP, classifier and Wi-Fi telemetry with a watchdog |

Modules 04 to 09 use example data instead of a live sensor, so you get the same results every time.

## Get started

Install Rust from [rustup.rs](https://rustup.rs), then:

```bash
git clone https://github.com/saikiranbollu/edgesense.git
cd edgesense/desktop/edgesense_00a
cargo run
cargo test
```

Each desktop module has a `compile_errors/` folder with code that is meant to fail. To see the ownership error from the first video:

```bash
rustc --emit=metadata compile_errors/02_e0382_moved_value.rs
```

## Build the firmware

Build from inside a module folder. Its `rust-toolchain.toml` tells `rustup` to install the RISC-V target for you.

```bash
cd firmware/edgesense_m01_blink
cargo build --release
```

### Run it in the simulator

1. Install the **Wokwi Simulator** extension in VS Code and activate its licence.
2. Build the module as shown above.
3. Open the module's folder in VS Code and run **Wokwi: Start Simulator** from the command palette.

### Run it on a board

You need an ESP32-C3-DevKitM-1, a red LED and a 330 Ω resistor. Each module's `diagram.json` shows the wiring; the LED is on GPIO 10. Install [`espflash`](https://github.com/esp-rs/espflash), connect the board over USB, then:

```bash
cargo run --release
```

Module 09 reads its Wi-Fi settings when it is built, so they never go into the source code:

```bash
cd firmware/edgesense_m09_wifi_ship
EDGESENSE_SSID="YourWiFi" EDGESENSE_PASSWORD="YourPassword" \
  EDGESENSE_SERVER_IP="192.168.1.50" cargo run --release
```

The built firmware file does contain them, so don't share that file.

## Check everything

```bash
bash verify_all.sh
```

This runs all 19 unit tests and builds all 9 firmware modules.

## Licence

[MIT](LICENSE)
