//! EdgeSense Module 00A — Desktop Vibration Sample Buffer
//! Demonstrates: `const`, `let mut`, `i16`, `Vec<i16>`, `&mut [i16]` exclusive borrow,
//! and `&[i16]` shared read-only borrow.

const ALERT_THRESHOLD: i16 = 500;

fn apply_offset(data: &mut [i16], offset: i16) {
    for sample in data.iter_mut() {
        *sample = sample.saturating_add(offset);
    }
}

fn find_peak(data: &[i16]) -> i16 {
    let mut peak: i16 = 0;
    for &sample in data {
        let magnitude = sample.saturating_abs();
        if magnitude > peak {
            peak = magnitude;
        }
    }
    peak
}

fn main() {
    let sensor_id: u8 = 1;
    let mut samples: Vec<i16> = vec![120, 412, -535, 389, 274];

    println!("EdgeSense sensor #{sensor_id} — raw samples: {samples:?}");

    // Exclusive mutable borrow to remove -12 DC calibration drift in place
    apply_offset(&mut samples, -12);
    println!("Calibrated samples: {samples:?}");

    // Shared read-only borrow to compute peak amplitude without moving `samples`
    let peak = find_peak(&samples);
    println!("Peak amplitude: {peak} (threshold: {ALERT_THRESHOLD})");

    if peak >= ALERT_THRESHOLD {
        println!("STATUS: ALERT — inspect motor bearings!");
    } else {
        println!("STATUS: NORMAL");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_calibrates_in_place() {
        let mut buf = vec![100, -50, 12];
        apply_offset(&mut buf, -12);
        assert_eq!(buf, vec![88, -62, 0]);
    }

    #[test]
    fn peak_handles_negative_vibrations() {
        let buf = [120, 412, -547, 389];
        assert_eq!(find_peak(&buf), 547);
    }

    #[test]
    fn peak_of_empty_slice_is_zero() {
        assert_eq!(find_peak(&[]), 0);
    }
}
