//! Section 02 intentional error demo: `error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option``
//! Run with: `rustc --crate-type bin compile_errors/01_e0277_question_mark_in_main.rs --emit=metadata`

fn main() {
    let val: i16 = "412".parse()?;
    println!("{val}");
}
