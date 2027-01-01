#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
    main,
};
use log::info;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_log::init_uart!(peripherals);

    let mut led = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());
    let mut buzzer = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());
    buzzer.set_low();
    let delay = Delay::new();

    info!("EdgeSense booted");
    loop {
        led.toggle();
        info!("heartbeat: LED {}", if led.is_set_high() { "on" } else { "off" });
        delay.delay_millis(500);
    }
}
