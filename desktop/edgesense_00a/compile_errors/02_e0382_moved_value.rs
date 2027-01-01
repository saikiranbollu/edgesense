//! Section 03 intentional error demo: `error[E0382]: borrow of moved value: raw_samples`
//! Run with: `rustc --crate-type bin compile_errors/02_e0382_moved_value.rs --emit=metadata`
#![allow(unused_variables)]
fn main() {
    let raw_samples = vec![120_i16, 412, 389];
    let moved_samples = raw_samples;
    println!("{raw_samples:?}");
}
