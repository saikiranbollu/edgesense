#![allow(dead_code)]
use std::mem::size_of;

enum SensorError {
    BusTimeout,
    EndOfStream,
}

fn main() {
    let error = size_of::<SensorError>();
    let text = size_of::<String>();

    println!("SensorError: {error} byte");
    println!("String:      {text} bytes + heap");
}
