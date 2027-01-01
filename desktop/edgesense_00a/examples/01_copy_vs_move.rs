//! Section 03 demo: `i16` implements `Copy`, so assigning `a` to `b` copies 2 bytes on the stack.

fn main() {
    let a: i16 = 412;
    let b = a;
    println!("Stack Copy demo: a={a}, b={b}");
}
