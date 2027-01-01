//! Section 01 intentional error demo: `error[E0384]: cannot assign twice to immutable variable`
//! Run with: `rustc --crate-type bin compile_errors/01_immutable_assign.rs --emit=metadata`

fn main() {
    let raw_sample: i16 = 412;
    raw_sample = 520;
    println!("{raw_sample}");
}
