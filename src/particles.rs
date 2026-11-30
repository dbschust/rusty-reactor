//! Rusty Reactor
//! Daniel Schuster 2026

use Unit::*;

const HEIGHT: usize = 10;
const WIDTH: usize = 20;

/// A Nuclide represents a proton or neutron, with a mass, velocity, and direction.
/// A Nuclide with a Pos charge represents a proton, Zero charge a neutron.
#[derive(Debug, Clone, Copy)]
pub struct Nuclide {
    loc: (u8, u8),
    mass: f32,
    dir: (Unit, Unit),
    vel: f32,
    charge: Unit,
}

impl Nuclide {
    pub fn new(loc: (u8, u8), mass: f32, dir: (Unit, Unit), vel: f32, charge: Unit) -> Nuclide {
        Nuclide {
            loc,
            mass,
            dir,
            vel,
            charge,
        }
    }
    pub fn display(&self) {
        match self.charge {
            Pos => print!("p"),
            Zero => print!("n"),
            Neg => print!("e"),
        }
    }

    /// Function to check if a particle is within collision range of
    /// the self particle.  A particle is in collision range if it is
    /// within +/- 1 in both x and y location coordinates.
    fn in_collision_range(&self, p: &Nuclide) -> bool {
        let (x1, y1) = self.loc;
        let (x2, y2) = p.loc;
        let res = (0..=1).contains(&x1.abs_diff(x2)) && (0..=1).contains(&y1.abs_diff(y2));
        eprintln!(
            "In in_collision_range(), result = {} for selfloc={:?} and ploc={:?}",
            res, self.loc, p.loc
        );
        res
    }

    /// Function to update the direction and velocity of two
    /// colliding particles.
    fn collide(&mut self, p: &mut Nuclide) {
        let temp = update_dir(self.dir);
        self.dir = temp;
        let temp = update_dir(p.dir);
        p.dir = temp;

        self.vel *= 0.8;
        p.vel *= 0.8;
    }

    /// Function for self to absorb the incoming particle p.  The self
    /// particle should be the one with larger mass.
    fn absorb(&mut self, p: &mut Nuclide) {
        self.mass += p.mass;

        // p will alway have smaller mass since it is being absorbed
        // this will reduce velocity of self based on mass ratio.
        self.vel *= p.mass / self.mass;

        //delete p
    }

    fn same_loc(&self, p: &Nuclide) -> bool {
        self.loc == p.loc
    }

    /*
    fn calc_normal_vector(&self, p: &Nuclide) -> (f32, f32) {

    }
    */
}

/// Updates a direction after a collision.
fn update_dir(dir: (Unit, Unit)) -> (Unit, Unit) {
    let (x, y) = dir;
    let mut new = Zero;
    match y {
        Pos => {
            new = Neg;
        }
        Neg => {
            new = Pos;
        }
        _ => {}
    }
    (x, new)
}

/// Area represents the region in which particles will interact
/// with each other.
#[derive(Debug, Clone)]
pub struct Area {
    //height: usize,
    //width: usize,
    //board: Vec<Vec<Option<Nuclide>>>,
    board: [[&'static str; WIDTH]; HEIGHT],
    particles: Vec<Nuclide>,
}

impl Area {
    pub fn new() -> Area {
        //let squares = vec![None; height * width];
        let squares = [["."; WIDTH]; HEIGHT];
        Area {
            //height,
            //width,
            board: squares,
            particles: Vec::new(),
        }
    }

    /// moves an existing nuclide into the board area
    /// at coordinate x,y.
    pub fn add(&mut self, nuclide: Nuclide) {
        self.particles.push(nuclide);
    }

    /// displays the current state of the board, with . for empty locations,
    /// p for a proton, n for a neutron
    pub fn display(&self) {
        for row in &self.board {
            for square in row {
                print!("{}", square);
            }
            println!();
        }
    }

    /// function to update the current status of the board one iteration
    fn update(&mut self) {
        // clone area to tmp
        let _temp = self.clone();
        // check for collisions
        // handle collision logic
        // update locations based on direction/velocity
        // update self to temp
    }

    /// Checks if a particle collides with any other particles.  Returns
    /// None if no collisions were found, otherwise returns Some() with the
    /// first particle within collision range.
    pub fn check_collides(&self, p1: &Nuclide) -> Option<Nuclide> {
        for p in &self.particles {
            if p.in_collision_range(p1) && !p.same_loc(p1) {
                eprintln!("in check_collides(), found collision");
                return Some(*p);
                //collide
            }
        }
        None
    }

    fn absorb(&mut self, p1: &mut Nuclide, p2: &mut Nuclide) {
        p1.absorb(p2);

        todo!();
        // remove p2 from self (vector of Nuclides).  may have to do an
        // enumerate call at some point when checking for collisions/absorptions
        // to allow passing around the index to remove from vector
        // should be able to just use swap_remove for efficiency since the order
        // of elements in the vector doesn't matter
    }
}

/// Represents the charge of a single particle
#[derive(Debug, Clone, Copy)]
pub enum Unit {
    Neg = -1,
    Zero = 0,
    Pos = 1,
}

/*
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
