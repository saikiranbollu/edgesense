#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::i2c::master::{Config as I2cConfig, I2c};
use esp_hal::main;
use esp_hal::spi::Mode;
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::time::Rate;

esp_bootloader_esp_idf::esp_app_desc!();

const MPU6050_ADDR: u8 = 0x68;
const REG_PWR_MGMT_1: u8 = 0x6B;
const REG_ACCEL_XOUT_H: u8 = 0x3B;
const VIBRATION_ALERT_THRESHOLD: i16 = 22_000;

/// Recorded motor vibration frames `(x, y, z)` stored in flash (0 bytes SRAM).
/// Healthy baseline (~16384 Z = 1g) followed by a simulated bearing-fault spike.
const RECORDED_MOTOR_DATASET: &[(i16, i16, i16)] = &[
    (110, -85, 16_340),
    (145, 92, 16_410),
    (-120, 64, 16_390),
    (420, -310, 16_800),
    (6_450, -5_200, 24_900),
    (-7_100, 6_850, 26_120),
    (180, -90, 16_360),
];

fn peak_axis(x: i16, y: i16, z: i16) -> i16 {
    x.saturating_abs()
        .max(y.saturating_abs())
        .max(z.saturating_abs())
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_log::init_uart!(peripherals);

    let mut alert_led = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());

    // 1. Configure I2C0 for Wokwi's MPU6050 accelerometer (400 kHz)
    let mut i2c = I2c::new(
        peripherals.I2C0,
        I2cConfig::default().with_frequency(Rate::from_khz(400)),
    )
    .expect("I2C0 init failed")
    .with_sda(peripherals.GPIO6)
    .with_scl(peripherals.GPIO7);

    // 2. Configure SPI2 side-by-side (1 MHz, Mode 0) for high-speed peripherals
    let mut spi = Spi::new(
        peripherals.SPI2,
        SpiConfig::default()
            .with_frequency(Rate::from_khz(1_000))
            .with_mode(Mode::_0),
    )
    .expect("SPI2 init failed")
    .with_sck(peripherals.GPIO0)
    .with_mosi(peripherals.GPIO1)
    .with_miso(peripherals.GPIO2);

    // Wake MPU6050 out of sleep mode
    match i2c.write(MPU6050_ADDR, &[REG_PWR_MGMT_1, 0x00]) {
        Ok(()) => log::info!("MPU6050 awake on I2C0 (addr=0x68)"),
        Err(e) => log::warn!("MPU6050 wake failed (falling back to dataset): {:?}", e),
    }

    let delay = Delay::new();
    let mut replay_idx: usize = 0;

    loop {
        let mut raw = [0u8; 6];
        let (x, y, z, source) = match i2c.write_read(MPU6050_ADDR, &[REG_ACCEL_XOUT_H], &mut raw) {
            Ok(()) => {
                let lx = i16::from_be_bytes([raw[0], raw[1]]);
                let ly = i16::from_be_bytes([raw[2], raw[3]]);
                let lz = i16::from_be_bytes([raw[4], raw[5]]);
                (lx, ly, lz, "MPU6050-I2C")
            }
            Err(_) => {
                let (rx, ry, rz) = RECORDED_MOTOR_DATASET[replay_idx];
                replay_idx = (replay_idx + 1) % RECORDED_MOTOR_DATASET.len();
                (rx, ry, rz, "FLASH-REPLAY")
            }
        };

        let peak = peak_axis(x, y, z);
        if peak >= VIBRATION_ALERT_THRESHOLD {
            alert_led.set_high();
            log::warn!("[{}] ALERT x={} y={} z={} (peak={})", source, x, y, z, peak);
        } else {
            alert_led.set_low();
            log::info!("[{}] x={} y={} z={} (peak={})", source, x, y, z, peak);
        }

        // Send a 2-byte telemetry frame over SPI2 to demonstrate full-duplex bus usage
        let _ = spi.write(&peak.to_be_bytes());
        delay.delay_millis(500);
    }
}
