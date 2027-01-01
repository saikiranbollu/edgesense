//! EdgeSense Module 00B — Structs, Data-Carrying Enums & Exhaustive `match`

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Axis {
    X,
    Y,
    Z,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VibrationReading {
    timestamp_ms: u32,
    x: i16,
    y: i16,
    z: i16,
}

impl VibrationReading {
    fn new(timestamp_ms: u32, x: i16, y: i16, z: i16) -> Self {
        Self {
            timestamp_ms,
            x,
            y,
            z,
        }
    }

    /// Returns `(dominant_axis, peak_magnitude)` using a shared read-only borrow.
    fn peak_axis(&self) -> (Axis, i16) {
        let ax = self.x.saturating_abs();
        let ay = self.y.saturating_abs();
        let az = self.z.saturating_abs();

        if ax >= ay && ax >= az {
            (Axis::X, ax)
        } else if ay >= az {
            (Axis::Y, ay)
        } else {
            (Axis::Z, az)
        }
    }

    /// Removes a calibration/gravity offset from the Z axis in place.
    fn apply_z_offset(&mut self, offset: i16) {
        self.z = self.z.saturating_add(offset);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AlertState {
    Idle,
    Normal,
    Warning { peak: i16 },
    Critical { peak: i16, axis: Axis },
}

fn classify_window(readings: &[VibrationReading]) -> AlertState {
    if readings.is_empty() {
        return AlertState::Idle;
    }

    let mut worst_peak: i16 = 0;
    let mut worst_axis = Axis::X;

    for reading in readings {
        let (axis, peak) = reading.peak_axis();
        if peak > worst_peak {
            worst_peak = peak;
            worst_axis = axis;
        }
    }

    match worst_peak {
        0..=499 => AlertState::Normal,
        500..=999 => AlertState::Warning { peak: worst_peak },
        _ => AlertState::Critical {
            peak: worst_peak,
            axis: worst_axis,
        },
    }
}

fn format_alert(state: AlertState) -> &'static str {
    match state {
        AlertState::Idle => "IDLE — waiting for samples",
        AlertState::Normal => "NORMAL — motor vibration within limits",
        AlertState::Warning { .. } => "WARNING — elevated vibration detected",
        AlertState::Critical { .. } => "CRITICAL — stop motor and inspect bearings",
    }
}

fn report_state(label: &str, state: AlertState) {
    let summary = format_alert(state);
    match state {
        AlertState::Idle | AlertState::Normal => {
            println!("[{label}] {summary}");
        }
        AlertState::Warning { peak } => {
            println!("[{label}] {summary} (peak={peak})");
        }
        AlertState::Critical { peak, axis } => {
            println!("[{label}] {summary} (peak={peak}, axis={axis:?})");
        }
    }
}

fn main() {
    let idle_window: [VibrationReading; 0] = [];
    report_state("Window 0", classify_window(&idle_window));

    let mut normal_window = [
        VibrationReading::new(100, 120, -90, 1020),
        VibrationReading::new(110, 180, 140, 1045),
    ];
    for r in &mut normal_window {
        r.apply_z_offset(-1000); // Remove 1g baseline
    }
    report_state("Window 1", classify_window(&normal_window));

    let mut fault_window = vec![
        VibrationReading::new(200, 220, -310, 1420),
        VibrationReading::new(210, 410, 620, 2180),
    ];
    for r in &mut fault_window {
        r.apply_z_offset(-1000);
    }
    println!("Latest calibrated reading: {:?}", fault_window[1]);
    report_state("Window 2", classify_window(&fault_window));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_window_is_idle() {
        assert_eq!(classify_window(&[]), AlertState::Idle);
    }

    #[test]
    fn warning_threshold_triggers_warning() {
        let w = [VibrationReading::new(10, 100, -520, 200)];
        assert_eq!(classify_window(&w), AlertState::Warning { peak: 520 });
    }

    #[test]
    fn critical_threshold_reports_dominant_axis() {
        let w = [
            VibrationReading::new(10, 300, 200, 100),
            VibrationReading::new(20, 200, 400, -1250),
        ];
        assert_eq!(
            classify_window(&w),
            AlertState::Critical {
                peak: 1250,
                axis: Axis::Z,
            }
        );
    }
}
