//! Zero-heap quantized `int8` TinyML anomaly classifier for ESP32-C3.
//! All weights and biases live in `.rodata` (Flash) via `const`, consuming 0 bytes of SRAM.

/// Predicted motor health state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultClass {
    Healthy,
    BearingImpact,
    LooseMount,
}

impl FaultClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Healthy => "HEALTHY",
            Self::BearingImpact => "BEARING_IMPACT",
            Self::LooseMount => "LOOSE_MOUNT",
        }
    }

    pub const fn is_fault(self) -> bool {
        !matches!(self, Self::Healthy)
    }
}

/// Quantized input features `[rms_q, peak_q, crest_q]` in `0..=127`.
pub fn quantize_features(rms_mg: u32, peak_ac_mg: u32, crest_x10: u32) -> [i8; 3] {
    let rms_q = ((rms_mg.min(500) * 127) / 500) as i8;
    let peak_q = ((peak_ac_mg.min(800) * 127) / 800) as i8;
    let crest_q = ((crest_x10.min(40) * 127) / 40) as i8;
    [rms_q, peak_q, crest_q]
}

// Hidden layer (4 neurons x 3 inputs) stored in Flash (.rodata).
// Neuron 0: low-vibration detector (healthy)
// Neuron 1: high-energy + high-peak detector (bearing impact)
// Neuron 2: high-RMS + low-crest detector (loose mount)
// Neuron 3: general energy gate
const W1: [[i8; 3]; 4] = [
    [-40, -30, 10],
    [-15, 55, 10],
    [55, -25, -15],
    [30, 20, 0],
];
const B1: [i32; 4] = [1800, -2500, -1000, -1600];

// Output layer (3 classes x 4 hidden neurons) stored in Flash (.rodata).
// Row 0 = Healthy, Row 1 = BearingImpact, Row 2 = LooseMount.
const W2: [[i8; 4]; 3] = [
    [50, -40, -40, -30],
    [-35, 60, -25, 15],
    [-35, -25, 60, 15],
];
const B2: [i32; 3] = [200, -100, -100];

/// Quantized `int8` fully-connected layer with ReLU and power-of-two requantization (`>> 5`).
/// Mirrors the `i8 * i8 -> i32` multiply-accumulate kernel accelerated by Espressif's ESP-NN.
fn dense_relu<const IN: usize, const OUT: usize>(
    input: &[i8; IN],
    weights: &[[i8; IN]; OUT],
    bias: &[i32; OUT],
) -> [i8; OUT] {
    let mut out = [0i8; OUT];
    let mut o = 0;
    while o < OUT {
        let mut acc = bias[o];
        let mut i = 0;
        while i < IN {
            acc += i32::from(input[i]) * i32::from(weights[o][i]);
            i += 1;
        }
        let shifted = (acc >> 5).clamp(0, 127);
        out[o] = shifted as i8;
        o += 1;
    }
    out
}

/// Runs forward inference and returns `(FaultClass, [healthy_score, bearing_score, mount_score])`.
pub fn infer(input: &[i8; 3]) -> (FaultClass, [i32; 3]) {
    let hidden = dense_relu(input, &W1, &B1);

    let mut logits = [0i32; 3];
    let mut c = 0;
    while c < 3 {
        let mut acc = B2[c];
        let mut h = 0;
        while h < 4 {
            acc += i32::from(hidden[h]) * i32::from(W2[c][h]);
            h += 1;
        }
        logits[c] = acc;
        c += 1;
    }

    let class = if logits[0] >= logits[1] && logits[0] >= logits[2] {
        FaultClass::Healthy
    } else if logits[1] >= logits[2] {
        FaultClass::BearingImpact
    } else {
        FaultClass::LooseMount
    };

    (class, logits)
}
