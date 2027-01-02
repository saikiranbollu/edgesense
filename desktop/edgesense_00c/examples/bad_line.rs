fn main() {
    let line = "130, BAD_DATA, 10, 20";

    let text = line.split(',').nth(1).unwrap_or("").trim();

    match text.parse::<i16>() {
        Ok(x) => println!("x = {x}"),
        Err(e) => println!("bad value {text}: {e}"),
    }
}
