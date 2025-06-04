use enigo::{Coordinate, Enigo, Mouse, Settings};
use mouse_position::mouse_position::Mouse as MousePosition;
use std::thread::sleep;
use std::time::Duration;

fn main() {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    let mut positive = true;
    let mut counter = 0;
    loop {
        let pos = MousePosition::get_mouse_position();

        let pos = match pos {
            MousePosition::Position { x, y } => (x, y),
            MousePosition::Error => (0, 0),
        };

        let dir = if positive { 1 } else { -1 };

        enigo.move_mouse(pos.0 + dir, pos.1, Coordinate::Abs);
        println!("{} jiggle", rotation(counter));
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
