#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig},
    main,
};
use log::info;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_log::init_uart!(peripherals);

    let mut led = Input::new(peripherals.GPIO10, InputConfig::default());
    let delay = Delay::new();

    info!("EdgeSense booted");
    loop {
        led.set_high();
        delay.delay_millis(500);
    }
}
