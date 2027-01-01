#![no_std]
#![no_main]

mod dsp;

use dsp::{extract_features, lowpass_3tap};
use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    delay::Delay,
    gpio::{Level, Output, OutputConfig},
};

esp_bootloader_esp_idf::esp_app_desc!();

/// RMS threshold (milli-g) above which GPIO 10 flags a bearing/mount anomaly.
const RMS_ALERT_MG: u32 = 220;

/// Three 16-sample motor vibration windows stored in Flash (milli-g, including +1000 mg gravity DC).
const WINDOWS: [(&str, [i16; 16]); 3] = [
    (
        "HEALTHY_MOTOR",
        [
            1000, 1012, 1016, 1012, 1000, 988, 984, 988,
            1000, 1012, 1016, 1012, 1000, 988, 984, 988,
        ],
    ),
    (
        "BEARING_IMPACTS",
        [
            1000, 996, 1004, 998, 1002, 998, 1004, 2850,
            996, 1004, 998, 1002, 1000, 996, 1004, 998,
        ],
    ),
    (
        "LOOSE_MOUNT_SHAKE",
        [
            1000, 1320, 1460, 1320, 1000, 680, 540, 680,
            1000, 1320, 1460, 1320, 1000, 680, 540, 680,
        ],
    ),
];

#[esp_hal::main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
    esp_log::init_uart!(peripherals);

    let delay = Delay::new();
    let mut led = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());

    log::info!("EdgeSense Module 07: No-FPU Fixed-Point DSP booted (target=riscv32imc)");

    let mut idx: usize = 0;
    loop {
        let (label, raw_window) = WINDOWS[idx];
        idx = (idx + 1) % WINDOWS.len();

        let filtered = lowpass_3tap(&raw_window);
        let features = extract_features(&filtered);

        let is_alert = features.rms_mg >= RMS_ALERT_MG;
        if is_alert {
            led.set_high();
        } else {
            led.set_low();
        }

        log::info!(
            "[{}] mean={} mg | rms={} mg | peak_ac={} mg | crest={}.{}x | alert={}",
            label,
            features.mean_mg,
            features.rms_mg,
            features.peak_ac_mg,
            features.crest_factor_x10 / 10,
            features.crest_factor_x10 % 10,
            is_alert
        );

        delay.delay_millis(1_500);
    }
}
