//! Rusty Reactor
//! Daniel Schuster 2026

mod particles;
use crate::particles::{Unit::*, *};

fn main() {
    // Create display area and populate it with some particles
    let mut area = Area::new();
    let nuclide1 = Nuclide::new((3, 4), 4.5, (Pos, Zero), 3.0, Pos);
    let nuclide2 = Nuclide::new((5, 8), 3.0, (Neg, Pos), 2.4, Zero);
    area.add(nuclide1);
    area.add(nuclide2);

    area.display();
    area.check_collides(&nuclide1);
}
