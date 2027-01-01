//! Zero-heap, no-FPU fixed-point DSP primitives for ESP32-C3 (`riscv32imc`).

/// Extracted vibration features for one fixed-size sample window (all integer math).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VibrationFeatures {
    /// DC offset / mean value in milli-g.
    pub mean_mg: i32,
    /// Root-Mean-Square (AC energy after DC removal) in milli-g.
    pub rms_mg: u32,
    /// Maximum absolute AC deviation from the mean in milli-g.
    pub peak_ac_mg: u32,
    /// Fixed-point crest factor scaled by 10 (e.g. 24 means 2.4x).
    pub crest_factor_x10: u32,
}

/// 3-tap binomial low-pass FIR filter: `(x[i-1] + 2*x[i] + x[i+1]) >> 2`.
/// Uses `i32` intermediates so `i16` inputs can never overflow.
pub fn lowpass_3tap<const N: usize>(input: &[i16; N]) -> [i16; N] {
    let mut out = [0i16; N];
    if N < 3 {
        out.copy_from_slice(input);
        return out;
    }

    out[0] = input[0];
    out[N - 1] = input[N - 1];

    let mut i = 1;
    while i + 1 < N {
        let acc = i32::from(input[i - 1])
            + (i32::from(input[i]) << 1)
            + i32::from(input[i + 1]);
        out[i] = (acc >> 2) as i16;
        i += 1;
    }
    out
}

/// Computes DC mean, AC RMS, peak AC amplitude, and fixed-point crest factor (`x10`)
/// without touching software floating-point routines.
pub fn extract_features(samples: &[i16]) -> VibrationFeatures {
    if samples.is_empty() {
        return VibrationFeatures {
            mean_mg: 0,
            rms_mg: 0,
            peak_ac_mg: 0,
            crest_factor_x10: 0,
        };
    }

    let n = samples.len() as i64;
    let mut sum: i64 = 0;
    for &s in samples {
        sum += i64::from(s);
    }
    let mean_mg = (sum / n) as i32;

    let mut energy_acc: u64 = 0;
    let mut peak_ac_mg: u32 = 0;

    for &s in samples {
        let ac = i32::from(s) - mean_mg;
        let abs_ac = ac.unsigned_abs();
        if abs_ac > peak_ac_mg {
            peak_ac_mg = abs_ac;
        }
        let sq = u64::from(abs_ac) * u64::from(abs_ac);
        energy_acc = energy_acc.saturating_add(sq);
    }

    let variance = energy_acc / (samples.len() as u64);
    let rms_mg = variance.isqrt() as u32;

    let crest_factor_x10 = if rms_mg == 0 {
        0
    } else {
        peak_ac_mg.saturating_mul(10) / rms_mg
    };

    VibrationFeatures {
        mean_mg,
        rms_mg,
        peak_ac_mg,
        crest_factor_x10,
    }
}
