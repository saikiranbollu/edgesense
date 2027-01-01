#![no_std]
#![no_main]

mod tinyml;

use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
};
use tinyml::{infer, quantize_features};

esp_bootloader_esp_idf::esp_app_desc!();

/// Feature vectors extracted by Module 07's integer DSP: (label, rms_mg, peak_ac_mg, crest_x10).
const TEST_VECTORS: [(&str, u32, u32, u32); 3] = [
    ("HEALTHY_MOTOR", 10, 15, 15),
    ("BEARING_IMPACTS", 258, 810, 31),
    ("LOOSE_MOUNT_SHAKE", 278, 393, 14),
];

#[esp_hal::main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
    esp_log::init_uart!(peripherals);

    let delay = Delay::new();
    let mut led = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());

    log::info!("EdgeSense Module 08: Zero-Heap int8 TinyML Inference booted");

    let mut idx: usize = 0;
    loop {
        let (expected_label, rms_mg, peak_ac_mg, crest_x10) = TEST_VECTORS[idx];
        idx = (idx + 1) % TEST_VECTORS.len();

        let q_input = quantize_features(rms_mg, peak_ac_mg, crest_x10);
        let (predicted, logits) = infer(&q_input);

        if predicted.is_fault() {
            led.set_high();
        } else {
            led.set_low();
        }

        log::info!(
            "Sample={} | q_in={:?} | predicted={} | logits={:?} | led_alert={}",
            expected_label,
            q_input,
            predicted.as_str(),
            logits,
            predicted.is_fault()
        );

        delay.delay_millis(1_500);
    }
}
