//! Section 03 intentional error demo: `error[E0004]: non-exhaustive patterns`
//! Run with: `rustc --crate-type bin compile_errors/01_e0004_non_exhaustive.rs --emit=metadata`

enum AlertState {
    Idle,
    Normal,
    Warning { peak: i16 },
    Critical { peak: i16 },
    SensorDisconnected,
}

fn describe(state: AlertState) -> &'static str {
    match state {
        AlertState::Idle => "idle",
        AlertState::Normal => "normal",
        AlertState::Warning { .. } => "warning",
        AlertState::Critical { .. } => "critical",
    }
}

fn main() {
    println!("{}", describe(AlertState::SensorDisconnected));
}
