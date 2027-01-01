//! Section 04 intentional error demo: `error[E0502]: cannot borrow samples as mutable because it is also borrowed as immutable`
//! Run with: `rustc --crate-type bin compile_errors/03_e0502_mutable_borrow_conflict.rs --emit=metadata`

fn main() {
    let mut samples = vec![120_i16, 412, 389];
    let first_reading = &samples[0];
    samples.push(640);
    println!("First reading: {first_reading}");
}
