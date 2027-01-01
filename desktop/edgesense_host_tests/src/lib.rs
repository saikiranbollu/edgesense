//! Host-runnable unit test suite for EdgeSense Modules 01 through 09.
//! Run with: `cargo test`

#[path = "../../../firmware/edgesense_m07_dsp/src/dsp.rs"]
pub mod m07_dsp;

#[path = "../../../firmware/edgesense_m08_tinyml/src/tinyml.rs"]
pub mod m08_tinyml;

#[cfg(test)]
mod tests {
    use core::fmt::Write;
    use embedded_hal::digital::{ErrorType, OutputPin};
    use heapless::{Deque, String};

    use crate::m07_dsp::{extract_features, lowpass_3tap};
    use crate::m08_tinyml::{FaultClass, infer, quantize_features};

    // -------------------------------------------------------------------------
    // Module 01: GPIO 10 bitmask & ESP32-C3 MMIO register alignment
    // -------------------------------------------------------------------------
    #[test]
    fn m01_gpio10_register_constants_are_valid() {
        const GPIO_OUT_W1TS: usize = 0x6000_4008;
        const GPIO_OUT_W1TC: usize = 0x6000_400C;
        const GPIO_ENABLE_W1TS: usize = 0x6000_4024;
        const IO_MUX_GPIO10: usize = 0x6000_902C;
        const GPIO10_BIT: u32 = 1 << 10;

        assert_eq!(GPIO_OUT_W1TS % 4, 0);
        assert_eq!(GPIO_OUT_W1TC % 4, 0);
        assert_eq!(GPIO_ENABLE_W1TS % 4, 0);
        assert_eq!(IO_MUX_GPIO10 % 4, 0);
        assert_eq!(GPIO10_BIT, 1024);
    }

    // -------------------------------------------------------------------------
    // Module 02: embedded-hal 1.0 AlertIndicator with mock OutputPin
    // -------------------------------------------------------------------------
    #[derive(Default)]
    struct MockPin {
        high: bool,
    }

    impl ErrorType for MockPin {
        type Error = core::convert::Infallible;
    }

    impl OutputPin for MockPin {
        fn set_low(&mut self) -> Result<(), Self::Error> {
            self.high = false;
            Ok(())
        }
        fn set_high(&mut self) -> Result<(), Self::Error> {
            self.high = true;
            Ok(())
        }
    }

    struct AlertIndicator<L, B> {
        led: L,
        buzzer: B,
        active: bool,
    }

    impl<L: OutputPin, B: OutputPin> AlertIndicator<L, B> {
        fn new(led: L, buzzer: B) -> Self {
            Self {
                led,
                buzzer,
                active: false,
            }
        }
        fn toggle(&mut self) -> bool {
            self.active = !self.active;
            if self.active {
                let _ = self.led.set_high();
                let _ = self.buzzer.set_high();
            } else {
                let _ = self.led.set_low();
                let _ = self.buzzer.set_low();
            }
            self.active
        }
    }

    #[test]
    fn m02_alert_indicator_toggles_led_and_buzzer_in_sync() {
        let mut ind = AlertIndicator::new(MockPin::default(), MockPin::default());
        assert!(!ind.led.high && !ind.buzzer.high);

        assert!(ind.toggle());
        assert!(ind.led.high && ind.buzzer.high);

        assert!(!ind.toggle());
        assert!(!ind.led.high && !ind.buzzer.high);
    }

    // -------------------------------------------------------------------------
    // Module 03: MPU6050 big-endian decode & peak_axis saturation safety
    // -------------------------------------------------------------------------
    fn peak_axis(x: i16, y: i16, z: i16) -> i16 {
        x.saturating_abs()
            .max(y.saturating_abs())
            .max(z.saturating_abs())
    }

    #[test]
    fn m03_mpu6050_decode_and_peak_axis_handles_i16_min() {
        let raw: [u8; 6] = [0x00, 0x6E, 0xFF, 0xAB, 0x3F, 0xD4];
        let x = i16::from_be_bytes([raw[0], raw[1]]);
        let y = i16::from_be_bytes([raw[2], raw[3]]);
        let z = i16::from_be_bytes([raw[4], raw[5]]);
        assert_eq!((x, y, z), (110, -85, 16_340));
        assert_eq!(peak_axis(x, y, z), 16_340);
        assert_eq!(peak_axis(i16::MIN, 0, 100), i16::MAX);
    }

    // -------------------------------------------------------------------------
    // Module 04: heapless::Deque<i16, 16> ring buffer eviction & peak
    // -------------------------------------------------------------------------
    #[test]
    fn m04_ring_buffer_evicts_oldest_and_tracks_peak() {
        let mut ring: Deque<i16, 16> = Deque::new();
        for i in 0..20i16 {
            if ring.is_full() {
                let _ = ring.pop_front();
            }
            ring.push_back(i * -50).unwrap();
        }
        assert_eq!(ring.len(), 16);
        assert_eq!(ring.front().copied(), Some(-200));
        let peak = ring.iter().map(|s| s.saturating_abs()).max().unwrap_or(0);
        assert_eq!(peak, 950);
    }

    // -------------------------------------------------------------------------
    // Module 05: Embassy alert latching & ACK state transitions
    // -------------------------------------------------------------------------
    #[test]
    fn m05_alert_latch_and_operator_ack_transitions() {
        const THRESHOLD: i16 = 500;
        let mut latched = false;

        for &peak in &[120, 210, 640, 180] {
            if peak >= THRESHOLD {
                latched = true;
            }
        }
        assert!(latched, "Alert should remain latched after 640 mg spike");

        // Operator ACK clears latch
        latched = false;
        assert!(!latched);
    }

    // -------------------------------------------------------------------------
    // Module 06: OLED bar scaling & SPI DMA 4-byte frame encoding
    // -------------------------------------------------------------------------
    #[test]
    fn m06_oled_bar_width_and_spi_dma_frame_encoding() {
        let bar = |peak_mg: i16| -> u32 { ((peak_mg.clamp(0, 800) as u32) * 116) / 800 };
        assert_eq!(bar(-50), 0);
        assert_eq!(bar(0), 0);
        assert_eq!(bar(400), 58);
        assert_eq!(bar(800), 116);
        assert_eq!(bar(2000), 116);

        let peak_mg: i16 = 740;
        let frame: [u8; 4] = [0xEA, (peak_mg >> 8) as u8, (peak_mg & 0xFF) as u8, 1];
        assert_eq!(frame, [0xEA, 0x02, 0xE4, 0x01]);
    }

    // -------------------------------------------------------------------------
    // Module 07: Direct tests on edgesense_m07_dsp/src/dsp.rs
    // -------------------------------------------------------------------------
    #[test]
    fn m07_dsp_classifies_healthy_bearing_and_loose_mount_windows() {
        let healthy = [
            1000, 1012, 1016, 1012, 1000, 988, 984, 988, 1000, 1012, 1016, 1012, 1000, 988, 984,
            988,
        ];
        let bearing = [
            1000, 996, 1004, 998, 1002, 998, 1004, 2850, 996, 1004, 998, 1002, 1000, 996, 1004,
            998,
        ];
        let loose = [
            1000, 1320, 1460, 1320, 1000, 680, 540, 680, 1000, 1320, 1460, 1320, 1000, 680, 540,
            680,
        ];

        let fh = extract_features(&lowpass_3tap(&healthy));
        let fb = extract_features(&lowpass_3tap(&bearing));
        let fl = extract_features(&lowpass_3tap(&loose));

        assert_eq!((fh.mean_mg, fh.rms_mg, fh.peak_ac_mg, fh.crest_factor_x10), (999, 10, 15, 15));
        assert_eq!((fb.mean_mg, fb.rms_mg, fb.peak_ac_mg, fb.crest_factor_x10), (1115, 258, 810, 31));
        assert_eq!((fl.mean_mg, fl.rms_mg, fl.peak_ac_mg, fl.crest_factor_x10), (997, 278, 393, 14));
        assert!(fb.crest_factor_x10 > fl.crest_factor_x10);
    }

    #[test]
    fn m07_dsp_handles_empty_slice() {
        let f = extract_features(&[]);
        assert_eq!(f.mean_mg, 0);
        assert_eq!(f.rms_mg, 0);
        assert_eq!(f.peak_ac_mg, 0);
        assert_eq!(f.crest_factor_x10, 0);
    }

    // -------------------------------------------------------------------------
    // Module 08: Direct tests on edgesense_m08_tinyml/src/tinyml.rs
    // -------------------------------------------------------------------------
    #[test]
    fn m08_tinyml_classifies_all_three_motor_signatures() {
        let (c1, _) = infer(&quantize_features(10, 15, 15));
        let (c2, _) = infer(&quantize_features(258, 810, 31));
        let (c3, _) = infer(&quantize_features(278, 393, 14));

        assert_eq!(c1, FaultClass::Healthy);
        assert!(!c1.is_fault());

        assert_eq!(c2, FaultClass::BearingImpact);
        assert!(c2.is_fault());

        assert_eq!(c3, FaultClass::LooseMount);
        assert!(c3.is_fault());
    }

    // -------------------------------------------------------------------------
    // Module 09: Zero-heap JSON telemetry payload formatting
    // -------------------------------------------------------------------------
    #[test]
    fn m09_json_telemetry_payload_fits_in_heapless_string() {
        let mut payload: String<128> = String::new();
        write!(
            payload,
            "{{\"device\":\"edgesense-c3\",\"seq\":{},\"class\":\"{}\",\"alert\":{}}}",
            42, "BEARING_IMPACT", true
        )
        .unwrap();
        assert_eq!(
            payload.as_str(),
            "{\"device\":\"edgesense-c3\",\"seq\":42,\"class\":\"BEARING_IMPACT\",\"alert\":true}"
        );
    }
}
