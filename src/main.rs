//! Rusty Reactor
//! Daniel Schuster


const HEIGHT: usize = 10;
const WIDTH: usize = 20;

fn main() {
    // Create display area and populate it with some particles
    let mut area = Area::new();
    let nuclide1 = Nuclide::new(4.5, (Unit::Pos, Unit::Zero), 3.0, Unit::Pos);
    let nuclide2 = Nuclide::new(3.0, (Unit::Neg, Unit::Pos), 2.4, Unit::Zero);
    area.add(nuclide1, 2, 3);
    area.add(nuclide2, 5, 8);

    area.display();
}

/// A Nuclide represents a proton or neutron, with a mass, velocity, and direction.
/// A Nuclide with a Pos charge represents a proton, Zero charge a neutron.
#[derive(Debug, Clone, Copy)]
struct Nuclide {
    mass: f32,
    dir: (Unit, Unit),
    vel: f32,
    charge: Unit,
}

impl Nuclide {
    fn new(mass: f32, dir: (Unit, Unit), vel: f32, charge: Unit) -> Nuclide {
        Nuclide {
            mass,
            dir,
            vel,
            charge,
        }
    }
    fn display(&self) {
        match self.charge {
            Unit::Pos => print!("p"),
            Unit::Zero => print!("n"),
            Unit::Neg => print!("e"),
        }
    }
}

/// Area represents the region in which particles will interact
/// with each other.
#[derive(Debug, Clone)]
struct Area {
    //height: usize,
    //width: usize,
    //board: Vec<Vec<Option<Nuclide>>>,
    board: [[Option<Nuclide>; WIDTH]; HEIGHT],
}

impl Area {
    fn new(/*height: usize, width: usize*/) -> Area {
        //let squares = vec![None; height * width];
        let squares = [[None; WIDTH]; HEIGHT];
        Area {
            //height,
            //width,
            board: squares,
        }
    }

    /// moves an existing nuclide into the board area
    /// at coordinate x,y.
    fn add(&mut self, nuclide: Nuclide, x: usize, y: usize) {
        self.board[x][y] = Some(nuclide);
    }

    /// displays the current state of the board, with . for empty locations,
    /// p for a proton, n for a neutron
    fn display(&self) {
        for row in &self.board {
            for square in row {
                match square {
                    None => print!("."),
                    Some(x) => x.display(),
                }
            }
            println!();
        }
    }

    /// function to update the current status of the board one iteration
    fn update(&self) {
        todo!();
    }
}

/*
/// Represents the "direction" a particle is traveling, with up on the
/// screen corresponding to North.
#[derive(Debug, Clone, Copy)]
//struct Dir (Unit, Unit);
enum Dir {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}
*/

/// Represents the charge of a single particle
#[derive(Debug, Clone, Copy)]
enum Unit {
    Neg = -1,
    Zero = 0,
    Pos = 1,
}

/*
#[derive(Debug, Clone)]
struct Electron {
    dir: Dir,
    velocity: f32,
}

#[derive(Debug, Clone)]
struct Atom {
    //electrons: Vec<Electron>,
    protons: Vec<Nuclide>,
    neutrons: Vec<Nuclide>,

}

impl Atom {
    fn new(self, p: u8, n: u8) {
        todo!()
    }
}
*/

