//! EdgeSense Module 00C — `Option`, `Result`, `?`, Traits & Generics

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VibrationReading {
    timestamp_ms: u32,
    x: i16,
    y: i16,
    z: i16,
}

impl VibrationReading {
    fn peak(&self) -> i16 {
        self.x
            .saturating_abs()
            .max(self.y.saturating_abs())
            .max(self.z.saturating_abs())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParseError {
    BadColumnCount,
    InvalidNumber,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SensorError {
    BusTimeout,
    EndOfStream,
}

/// Parses `"timestamp_ms,x,y,z"` into a `VibrationReading` using `?`.
fn parse_csv_line(line: &str) -> Result<VibrationReading, ParseError> {
    let mut parts = line.split(',');
    let ts_str = parts.next().ok_or(ParseError::BadColumnCount)?;
    let x_str = parts.next().ok_or(ParseError::BadColumnCount)?;
    let y_str = parts.next().ok_or(ParseError::BadColumnCount)?;
    let z_str = parts.next().ok_or(ParseError::BadColumnCount)?;
    if parts.next().is_some() {
        return Err(ParseError::BadColumnCount);
    }

    let timestamp_ms: u32 = ts_str.trim().parse().map_err(|_| ParseError::InvalidNumber)?;
    let x: i16 = x_str.trim().parse().map_err(|_| ParseError::InvalidNumber)?;
    let y: i16 = y_str.trim().parse().map_err(|_| ParseError::InvalidNumber)?;
    let z: i16 = z_str.trim().parse().map_err(|_| ParseError::InvalidNumber)?;

    Ok(VibrationReading {
        timestamp_ms,
        x,
        y,
        z,
    })
}

/// Returns `Some(reading)` for the first reading exceeding `limit`, or `None`.
fn find_first_spike(readings: &[VibrationReading], limit: i16) -> Option<VibrationReading> {
    for &r in readings {
        if r.peak() >= limit {
            return Some(r);
        }
    }
    None
}

/// Hardware-independent sensor contract (mirrors `embedded-hal` in Module 2 & 3).
trait VibrationSensor {
    fn read_sample(&mut self) -> Result<VibrationReading, SensorError>;
}

struct MockMotorSensor {
    samples: Vec<VibrationReading>,
    cursor: usize,
}

impl VibrationSensor for MockMotorSensor {
    fn read_sample(&mut self) -> Result<VibrationReading, SensorError> {
        let reading = self
            .samples
            .get(self.cursor)
            .copied()
            .ok_or(SensorError::EndOfStream)?;
        self.cursor += 1;
        Ok(reading)
    }
}

struct FaultySensor;

impl VibrationSensor for FaultySensor {
    fn read_sample(&mut self) -> Result<VibrationReading, SensorError> {
        Err(SensorError::BusTimeout)
    }
}

/// Generic monitor step: works with ANY type implementing `VibrationSensor`.
/// Returns `Ok(true)` when the reading reaches the limit, and passes a sensor error on with `?`.
/// The compiler builds one version per sensor type, so the call costs nothing extra at run time.
fn run_monitor_step<S: VibrationSensor>(sensor: &mut S, limit: i16) -> Result<bool, SensorError> {
    let reading = sensor.read_sample()?;
    Ok(reading.peak() >= limit)
}

fn main() {
    let raw_lines = [
        "100, 110, -80, 95",
        "110, 210, 140, 190",
        "120, 190, -640, 220",
        "130, BAD_DATA, 10, 20",
    ];

    let mut parsed = Vec::new();
    for line in raw_lines {
        match parse_csv_line(line) {
            Ok(r) => {
                println!("Parsed: {r:?}");
                parsed.push(r);
            }
            Err(e) => println!("Skipped corrupt line `{line}` -> {e:?}"),
        }
    }

    match find_first_spike(&parsed, 500) {
        Some(spike) => println!("First spike >= 500: {spike:?}"),
        None => println!("No spikes detected."),
    }

    let mut mock = MockMotorSensor {
        samples: parsed,
        cursor: 0,
    };
    for step in 1..=3 {
        match run_monitor_step(&mut mock, 500) {
            Ok(true) => println!("Mock step {step}: ALERT!"),
            Ok(false) => println!("Mock step {step}: normal"),
            Err(e) => println!("Mock step {step}: error {e:?}"),
        }
    }

    let mut faulty = FaultySensor;
    println!("Faulty sensor check: {:?}", run_monitor_step(&mut faulty, 500));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_csv_line() {
        let r = parse_csv_line("100, 120, -90, 45").expect("valid line should parse");
        assert_eq!(r.timestamp_ms, 100);
        assert_eq!(r.peak(), 120);
    }

    #[test]
    fn rejects_corrupt_csv_line() {
        assert_eq!(parse_csv_line("100, xyz, 1, 2"), Err(ParseError::InvalidNumber));
        assert_eq!(parse_csv_line("100, 1, 2"), Err(ParseError::BadColumnCount));
    }

    #[test]
    fn generic_monitor_detects_alert_and_fault() {
        let mut mock = MockMotorSensor {
            samples: vec![
                VibrationReading { timestamp_ms: 10, x: 50, y: 20, z: 10 },
                VibrationReading { timestamp_ms: 20, x: 50, y: -700, z: 10 },
            ],
            cursor: 0,
        };
        assert_eq!(run_monitor_step(&mut mock, 500), Ok(false));
        assert_eq!(run_monitor_step(&mut mock, 500), Ok(true));
        assert_eq!(run_monitor_step(&mut mock, 500), Err(SensorError::EndOfStream));

        let mut faulty = FaultySensor;
        assert_eq!(run_monitor_step(&mut faulty, 500), Err(SensorError::BusTimeout));
    }
}
