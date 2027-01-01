#![no_std]
#![no_main]

use embedded_hal::digital::OutputPin;
use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};
use esp_hal::main;

esp_bootloader_esp_idf::esp_app_desc!();

/// Section 02 teaching module: minimal safe wrapper isolating `unsafe` atomic MMIO writes.
#[allow(dead_code)]
mod safe_mmio_demo {
    const GPIO_ENABLE_W1TS: *mut u32 = 0x6000_4024 as *mut u32;
    const GPIO_OUT_W1TS: *mut u32 = 0x6000_4008 as *mut u32;
    const GPIO_OUT_W1TC: *mut u32 = 0x6000_400C as *mut u32;
    const GPIO10_BIT: u32 = 1 << 10;

    pub struct SafeGpio10 {
        _private: (),
    }

    impl SafeGpio10 {
        /// # Safety
        /// Caller must ensure no other code concurrently configures or owns GPIO 10.
        pub unsafe fn take_unchecked() -> Self {
            // SAFETY: 0x6000_4024 is ESP32-C3 GPIO_ENABLE_W1TS (4-byte aligned, atomic set).
            unsafe { core::ptr::write_volatile(GPIO_ENABLE_W1TS, GPIO10_BIT) };
            Self { _private: () }
        }

        pub fn set_high(&mut self) {
            // SAFETY: 0x6000_4008 is atomic W1TS; writing bit 10 cannot race other pins.
            unsafe { core::ptr::write_volatile(GPIO_OUT_W1TS, GPIO10_BIT) };
        }

        pub fn set_low(&mut self) {
            // SAFETY: 0x6000_400C is atomic W1TC; clearing bit 10 cannot race other pins.
            unsafe { core::ptr::write_volatile(GPIO_OUT_W1TC, GPIO10_BIT) };
        }
    }
}

/// Chip-agnostic alert indicator built strictly on `embedded-hal` 1.0 traits.
struct AlertIndicator<L, B> {
    led: L,
    buzzer: B,
    active: bool,
}

impl<L, B> AlertIndicator<L, B>
where
    L: OutputPin,
    B: OutputPin,
{
    fn new(led: L, buzzer: B) -> Self {
        Self {
            led,
            buzzer,
            active: false,
        }
    }

    fn toggle(&mut self, delay: &Delay) -> bool {
        self.active = !self.active;
        if self.active {
            let _ = self.led.set_high();
            // Drive piezo buzzer with a short 1 kHz square-wave burst (50 cycles = 50 ms)
            // so both passive piezos and Wokwi's buzzer emit an audible tone.
            for _ in 0..50 {
                let _ = self.buzzer.set_high();
                delay.delay_micros(500);
                let _ = self.buzzer.set_low();
                delay.delay_micros(500);
            }
        } else {
            let _ = self.led.set_low();
            let _ = self.buzzer.set_low();
        }
        self.active
    }
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_log::init_uart!(peripherals);

    let led = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());
    let buzzer = Output::new(peripherals.GPIO5, Level::Low, OutputConfig::default());
    let button = Input::new(
        peripherals.GPIO9,
        InputConfig::default().with_pull(Pull::Up),
    );

    let mut indicator = AlertIndicator::new(led, buzzer);
    let delay = Delay::new();
    let mut was_pressed = false;

    log::info!("EdgeSense Module 02 ready — press GPIO 9 button to toggle alert");

    loop {
        let is_pressed = button.is_low();
        if is_pressed && !was_pressed {
            let active = indicator.toggle(&delay);
            log::info!("Button pressed -> AlertIndicator active={}", active);
            delay.delay_millis(200); // Simple debounce
        }
        was_pressed = is_pressed;
        delay.delay_millis(20);
    }
}
