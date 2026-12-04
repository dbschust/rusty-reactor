//! Rusty Reactor
//! Daniel Schuster 2026

use rand::RngExt;

mod particle;
use particle::*;

pub const WIDTH: f64 = 160.0;
pub const HEIGHT: f64 = 90.0;
pub const SCRAM_THRESHOLD: usize = 500;

/// Area represents the region in which particles will interact
/// with each other.
#[derive(Debug, Clone)]
pub struct Area {
    height: f64,
    width: f64,
    particles: Vec<Particle>,
}

impl Area {
    pub fn new() -> Self {
        Area {
            height: HEIGHT,
            width: WIDTH,
            particles: Vec::new(),
        }
    }

    /// moves an existing nuclide into the board area
    fn add(&mut self, particle: Particle) {
        self.particles.push(particle);
    }

    /// Creates num particles with randomized parameters,
    /// and adds them to the active Area.
    pub fn add_particles_random(&mut self, num: i32) {
        let mut rng = rand::rng();
        for _ in 0..num {
            let x = Particle::new(
                rng.random_range(0.0..WIDTH),  //x position
                rng.random_range(0.0..HEIGHT), //y position
                rng.random_range(-50.0..50.0), //dx velocity
                rng.random_range(-50.0..50.0), //dy velocity
                rng.random_range(0.4..2.2),    //radius
                rng.random_range(-2..2),       //charge
                Status::Live,                  //particle status
            );
            self.add(x);
        }
    }

    /// Updates the position of all particles based on the
    /// particle velocity (dx and dy) and the time elapsed (dt).
    /// Handles edges of the area by 'bouncing off' walls,
    /// reversing the appropriate velocity component.
    fn update_positions(&mut self, dt: f64) {
        for p in self.particles.iter_mut() {
            p.update_position(dt, self.width, self.height);
        }
    }

    /// Renders all current particles in the active area using ratatui
    pub fn render(&self, ctx: &mut ratatui::widgets::canvas::Context) {
        for p in &self.particles {
            p.render(ctx);
        }
    }

    /// Updates the state of all particles in the board.  First removes
    /// any particles that have been absorbed and need removed, then updates
    /// particle positions based on velocity and elapsed time (dt), then
    /// checks for collisions and updates velocities for any collisions.
    pub fn update_state(&mut self, dt: f64) {
        self.particles.retain(|p| !p.is_dead());
        self.update_positions(dt);
        self.safety_check();

        // loop through pairs of particles in the area
        for i in 0..self.particles.len() {
            for j in (i + 1)..self.particles.len() {
                // split vector to allow borrowing two particles mutably
                let (left, right) = self.particles.split_at_mut(j);
                let p1 = &mut left[i];
                let p2 = &mut right[0];
                // checks for collisions, updates particles if they collide
                // this handles the logic for determining collision type as well
                p1.collide(p2);
                // resolves any pending fissions, adds resulting fission
                // fragment particles to the active area
                if p1.is_fissile() {
                    let mut ffs = p1.fission();
                    self.particles.append(&mut ffs);
                }
            }
        }
    }

    /// Checks if the number of active particles has become excessive, and
    /// stops the program with a panic if so.  Prevents an uncontrolled
    /// reaction that could use excessive system resources.
    fn safety_check(&mut self) {
        if self.particles.len() >= SCRAM_THRESHOLD {
            panic!(
                "Your reactor was about to go prompt critical\n \
                    with {} active particles.  A scram (emergency shutdown)\n \
                    was inserted to avoid a meltdown (of your CPU).",
                self.particles.len()
            );
        }
    }
}

// Unit tests for the Area
#[cfg(test)]
mod tests {
    use super::*;

    fn particle(status: Status) -> Particle {
        Particle::new(10.0, 10.0, 0.0, 0.0, 1.0, 0, status)
    }

    #[test]
    fn new_area_starts_empty() {
        let area = Area::new();

        assert!(area.particles.is_empty());
        assert_eq!(area.width, WIDTH);
        assert_eq!(area.height, HEIGHT);
    }

    #[test]
    fn add_particles_random_adds_requested_count() {
        let mut area = Area::new();

        area.add_particles_random(5);

        assert_eq!(area.particles.len(), 5);
    }

    #[test]
    fn add_particles_random_with_negative_count_adds_none() {
        let mut area = Area::new();

        area.add_particles_random(-1);

        assert!(area.particles.is_empty());
    }

    #[test]
    fn update_state_removes_dead_particles() {
        let mut area = Area::new();
        area.add(particle(Status::Dead));
        area.add(particle(Status::Live));

        area.update_state(0.0);

        assert_eq!(area.particles.len(), 1);
    }

    #[test]
    #[should_panic(expected = "Your reactor was about to go prompt critical")]
    fn safety_check_panics_at_particle_limit() {
        let mut area = Area::new();

        for _ in 0..SCRAM_THRESHOLD {
            area.add(particle(Status::Live));
        }

        area.safety_check();
    }
}
