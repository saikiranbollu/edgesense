//! main returns nothing, so ? has nowhere to send an error.
//! Try it with rustc: it stops with error[E0277].

fn main() {
    let val: i16 = "412".parse()?;
    println!("{val}");
}
