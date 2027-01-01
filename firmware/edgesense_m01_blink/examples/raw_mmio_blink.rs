//! Module 01, Section 02 — Raw `unsafe` Memory-Mapped I/O demo on ESP32-C3 (GPIO 10).
//!
//! Run with:
//!   cargo build --release --example raw_mmio_blink
//!
//! Why GPIO 10?
//!   - GPIO 8 on DevKitM-1 drives a WS2812 RGB LED and acts as a boot-strapping pin.
//!   - GPIO 4 resets to a JTAG function (requires an extra IO_MUX register write on real silicon).
//!   - GPIO 10 defaults to standard GPIO, so `GPIO_ENABLE_W1TS` + `GPIO_OUT_REG` works directly.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::main;

esp_bootloader_esp_idf::esp_app_desc!();

const GPIO_OUT_REG: *mut u32 = 0x6000_4004 as *mut u32;
const GPIO_ENABLE_W1TS: *mut u32 = 0x6000_4024 as *mut u32;
const GPIO10_BIT: u32 = 1 << 10;

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_log::init_uart!(peripherals);
    let delay = Delay::new();

    // SAFETY: 0x6000_4024 is ESP32-C3's GPIO_ENABLE_W1TS register.
    // Writing (1 << 10) enables GPIO 10 as an output without affecting other pins.
    unsafe {
        core::ptr::write_volatile(GPIO_ENABLE_W1TS, GPIO10_BIT);
    }

    log::info!("EdgeSense raw unsafe MMIO demo started on GPIO 10");

    loop {
        // SAFETY: 0x6000_4004 is ESP32-C3's GPIO_OUT_REG.
        // Note: This read-modify-write is NOT interrupt-safe—which is why
        // `esp-hal` uses atomic W1TS/W1TC registers instead!
        unsafe {
            let current = core::ptr::read_volatile(GPIO_OUT_REG);
            core::ptr::write_volatile(GPIO_OUT_REG, current ^ GPIO10_BIT);
        }

        delay.delay_millis(500);
    }
}
