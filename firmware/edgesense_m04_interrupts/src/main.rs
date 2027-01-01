#![no_std]
#![no_main]

use core::cell::RefCell;

use critical_section::Mutex;
use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Event, Input, InputConfig, Io, Level, Output, OutputConfig, Pull};
use esp_hal::{handler, main};
use heapless::Deque;
use portable_atomic::{AtomicU32, Ordering};

esp_bootloader_esp_idf::esp_app_desc!();

/// Shared GPIO 9 button handle protected by a critical-section Mutex (zero `static mut`).
static BUTTON: Mutex<RefCell<Option<Input>>> = Mutex::new(RefCell::new(None));

/// ESP32-C3 (`riscv32imc`) lacks hardware atomic RMW instructions (`A` extension);
/// `portable-atomic` provides safe `fetch_add` via critical sections.
static BUTTON_PRESSES: AtomicU32 = AtomicU32::new(0);

#[handler]
fn gpio_isr() {
    critical_section::with(|cs| {
        if let Some(button) = BUTTON.borrow_ref_mut(cs).as_mut() {
            if button.is_interrupt_set() {
                BUTTON_PRESSES.fetch_add(1, Ordering::Relaxed);
                button.clear_interrupt();
            }
        }
    });
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_log::init_uart!(peripherals);

    let mut io = Io::new(peripherals.IO_MUX);
    io.set_interrupt_handler(gpio_isr);

    let mut button = Input::new(
        peripherals.GPIO9,
        InputConfig::default().with_pull(Pull::Up),
    );
    critical_section::with(|cs| {
        button.listen(Event::FallingEdge);
        BUTTON.borrow_ref_mut(cs).replace(button);
    });

    let mut alert_led = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());
    let delay = Delay::new();

    // Deterministic 16-sample ring buffer with zero heap allocation
    let mut ring: Deque<i16, 16> = Deque::new();
    let sample_pattern: [i16; 8] = [120, 180, -210, 340, 620, -710, 290, 150];
    let mut idx: usize = 0;
    let mut last_presses: u32 = 0;

    log::info!("EdgeSense Module 04 booted — press GPIO 9 button to fire ISR");

    loop {
        let sample = sample_pattern[idx];
        idx = (idx + 1) % sample_pattern.len();

        if ring.is_full() {
            let _ = ring.pop_front();
        }
        let _ = ring.push_back(sample);

        let peak = ring
            .iter()
            .map(|s| s.saturating_abs())
            .max()
            .unwrap_or(0);

        let presses = BUTTON_PRESSES.load(Ordering::Relaxed);
        if presses != last_presses {
            last_presses = presses;
            alert_led.toggle();
            log::warn!(
                "ISR event! button_presses={} | ring_len={} | window_peak={}",
                presses,
                ring.len(),
                peak
            );
        } else {
            log::info!("ring_len={}/16 | latest={} | window_peak={}", ring.len(), sample, peak);
        }

        delay.delay_millis(500);
    }
}
