//! One case is missing, so this stops with error[E0004].
//! Try: rustc compile_errors/01_e0004_non_exhaustive.rs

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
