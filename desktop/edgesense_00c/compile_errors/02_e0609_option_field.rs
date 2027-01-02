struct VibrationReading {
    y: i16,
}

fn find_first_spike() -> Option<VibrationReading> {
    None
}

fn main() {
    let spike = find_first_spike();
    println!("y = {}", spike.y);
}
