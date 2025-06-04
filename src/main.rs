use enigo::{Coordinate, Enigo, Mouse, Settings};
use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    let mut positive = true;
    let mut counter = 0;
    loop {
        let dir = if positive { 1 } else { -1 };

        if let Err(e) = enigo.move_mouse(dir, 0, Coordinate::Rel) {
            eprintln!("Error: {}", e);
        }

        print!("\r{} jiggle", rotation(counter));
        std::io::stdout().flush().unwrap();
        positive = !positive;
        counter += 1;
        counter %= usize::MAX;
        sleep(Duration::from_millis(1000));
    }
}

fn rotation(n: usize) -> char {
    let chars = ['|', '/', '-', '\\'];
    let m = n % chars.len();
    chars[m]
}
