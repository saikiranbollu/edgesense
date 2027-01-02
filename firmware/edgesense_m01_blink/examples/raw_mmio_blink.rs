//! Blinks GPIO 10 by hand: cargo build --release --example raw_mmio_blink
#![no_std]
#![no_main]

use core::ptr::{read_volatile, write_volatile};
use esp_backtrace as _;
use esp_hal::{delay::Delay, main};

esp_bootloader_esp_idf::esp_app_desc!();

const GPIO_ENABLE_W1TS: *mut u32 = 0x6000_4024 as *mut u32;
const GPIO_OUT: *mut u32 = 0x6000_4004 as *mut u32;
const BIT10: u32 = 1 << 10;

#[main]
fn main() -> ! {
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    // SAFETY: this is the output-enable register of the ESP32-C3.
    unsafe { write_volatile(GPIO_ENABLE_W1TS, BIT10) };

    loop {
        // SAFETY: a valid register, but other pins can be overwritten
        // if an interrupt changes them between the read and the write.
        unsafe {
            let pins = read_volatile(GPIO_OUT);
            write_volatile(GPIO_OUT, pins ^ BIT10);
        }
        delay.delay_millis(500);
    }
}
