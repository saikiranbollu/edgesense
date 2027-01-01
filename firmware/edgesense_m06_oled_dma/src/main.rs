#![no_std]
#![no_main]

use core::fmt::Write;
use embedded_graphics::{
    mono_font::{MonoTextStyleBuilder, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::{Baseline, Text},
};
use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    delay::Delay,
    dma_rx_buffer, dma_tx_buffer,
    gpio::{Level, Output, OutputConfig},
    i2c::master::{Config as I2cConfig, I2c},
    spi::{
        Mode,
        master::{Config as SpiConfig, Spi},
    },
    time::Rate,
};
use heapless::String;
use ssd1306::{I2CDisplayInterface, Ssd1306, prelude::*};

esp_bootloader_esp_idf::esp_app_desc!();

/// Simulated motor vibration peaks (milli-g) stored in Flash.
const RECORDED_PEAKS_MG: [i16; 10] = [110, 145, 220, 310, 580, 740, 420, 190, 135, 660];
const ALERT_THRESHOLD_MG: i16 = 500;

#[esp_hal::main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
    esp_log::init_uart!(peripherals);

    let delay = Delay::new();
    let mut led = Output::new(peripherals.GPIO10, Level::Low, OutputConfig::default());

    // 1. Safe 'static DMA buffers for SPI2 (GDMA channel 0 on ESP32-C3).
    // dma_rx_buffer! / dma_tx_buffer! place descriptors and buffers in DMA-accessible SRAM.
    let dma_rx_buf = dma_rx_buffer!(64).expect("valid RX DMA buf");
    let dma_tx_buf = dma_tx_buffer!(64).expect("valid TX DMA buf");

    let mut spi_dma = Spi::new(
        peripherals.SPI2,
        SpiConfig::default()
            .with_frequency(Rate::from_khz(1_000))
            .with_mode(Mode::_0),
    )
    .expect("SPI2 init")
    .with_sck(peripherals.GPIO0)
    .with_mosi(peripherals.GPIO1)
    .with_miso(peripherals.GPIO2)
    .with_dma(peripherals.DMA_CH0)
    .with_buffers(dma_rx_buf, dma_tx_buf);

    // 2. I2C0 at 400 kHz for the 128x64 SSD1306 OLED (GPIO 6 SDA, GPIO 7 SCL).
    let i2c = I2c::new(
        peripherals.I2C0,
        I2cConfig::default().with_frequency(Rate::from_khz(400)),
    )
    .expect("I2C0 init")
    .with_sda(peripherals.GPIO6)
    .with_scl(peripherals.GPIO7);

    let interface = I2CDisplayInterface::new(i2c);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    let oled_ready = display.init().is_ok();
    log::info!("EdgeSense Module 06 booted (OLED ready={})", oled_ready);

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_6X10)
        .text_color(BinaryColor::On)
        .build();
    let bar_fill = PrimitiveStyle::with_fill(BinaryColor::On);
    let bar_outline = PrimitiveStyle::with_stroke(BinaryColor::On, 1);

    let mut idx: usize = 0;
    loop {
        let peak_mg = RECORDED_PEAKS_MG[idx];
        idx = (idx + 1) % RECORDED_PEAKS_MG.len();

        let is_alert = peak_mg >= ALERT_THRESHOLD_MG;
        if is_alert {
            led.set_high();
        } else {
            led.set_low();
        }

        // Send a 4-byte telemetry frame over SPI2 using GDMA (CPU doesn't bit-bang bytes).
        let frame: [u8; 4] = [
            0xEA,
            (peak_mg >> 8) as u8,
            (peak_mg & 0xFF) as u8,
            u8::from(is_alert),
        ];
        let _ = spi_dma.write(&frame);

        if oled_ready {
            let _ = display.clear(BinaryColor::Off);

            let mut line1: String<24> = String::new();
            let _ = write!(line1, "EDGESENSE M06");
            let _ = Text::with_baseline(&line1, Point::new(0, 0), text_style, Baseline::Top)
                .draw(&mut display);

            let mut line2: String<24> = String::new();
            let _ = write!(line2, "PEAK: {} mg", peak_mg);
            let _ = Text::with_baseline(&line2, Point::new(0, 16), text_style, Baseline::Top)
                .draw(&mut display);

            let status = if is_alert { "STATUS: ALERT!" } else { "STATUS: OK" };
            let _ = Text::with_baseline(status, Point::new(0, 30), text_style, Baseline::Top)
                .draw(&mut display);

            // Draw a 120px-wide live vibration meter bar (0..800 mg mapped to 0..116 px).
            let bar_width = ((peak_mg.clamp(0, 800) as u32) * 116) / 800;
            let _ = Rectangle::new(Point::new(2, 48), Size::new(120, 12))
                .into_styled(bar_outline)
                .draw(&mut display);
            if bar_width > 0 {
                let _ = Rectangle::new(Point::new(4, 50), Size::new(bar_width, 8))
                    .into_styled(bar_fill)
                    .draw(&mut display);
            }

            let _ = display.flush();
        }

        log::info!(
            "OLED+DMA frame: peak={} mg, alert={}, spi_tx={:02X?}",
            peak_mg,
            is_alert,
            frame
        );
        delay.delay_millis(600);
    }
}
