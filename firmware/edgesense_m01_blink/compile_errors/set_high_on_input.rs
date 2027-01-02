#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig};
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::main;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_log::init_uart!(peripherals);

    // Red LED on GPIO 10, with a 330 ohm resistor to ground.
    let mut led = Output::new(
        peripherals.GPIO10,
        Level::Low,
        OutputConfig::default(),
    );

    // An input has no set_high: error E0599.
    let button = Input::new(
        peripherals.GPIO5,
        InputConfig::default(),
    );
    button.set_high();

    let delay = Delay::new();
    let mut tick: u32 = 0;
    log::info!("EdgeSense Module 01 booted");

    loop {
        led.toggle();
        tick = tick.wrapping_add(1);
        log::info!("EdgeSense LED toggled (tick={tick})");
        delay.delay_millis(500);
    }
}
