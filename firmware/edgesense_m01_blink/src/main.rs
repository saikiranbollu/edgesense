#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::main;

// Required by espflash and Wokwi's ESP-IDF bootloader in esp-hal 1.x
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    // Initialize esp-log over UART0 (replaces deprecated esp-println)
    esp_log::init_uart!(peripherals);

    // Safe HAL driver on GPIO 10 (external red LED + 330 Ohm resistor -> GND).
    // GPIO 10 avoids GPIO 8 (WS2812 RGB / boot pin) and GPIO 4 (default JTAG pin).
    let mut led = Output::new(
        peripherals.GPIO10,
        Level::Low,
        OutputConfig::default(),
    );

    // DEMO (Module 1, Section 04): Uncomment the line below and run `cargo check`
    // to capture a clean `error[E0382]: use of moved value: peripherals.GPIO10`
    // without extra unused-variable warnings:
    // let _buzzer = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());

    let delay = Delay::new();
    let mut tick: u32 = 0;

    log::info!("EdgeSense Module 01 booted on ESP32-C3 (GPIO 10)");

    loop {
        // Under the hood, esp-hal writes to atomic GPIO_OUT_W1TS / GPIO_OUT_W1TC
        led.toggle();
        tick = tick.wrapping_add(1);
        log::info!("EdgeSense LED toggled (tick={})", tick);
        delay.delay_millis(500);
    }
}
