//! Rusty Reactor
//! Daniel Schuster 2026

use std::f64::consts::PI;

use rand::RngExt;

// threshold above which particles get absorbed
const VEL_THRESHOLD: f64 = 20.0;
// difference between sizes above which particles get absorbed
const RADIUS_THRESHOLD: f64 = 1.0;
// radius threshold above which particles 'fission'
const SPLIT_THRESHOLD: f64 = 11.0;
// ratio of a particles 'mass' that gets split into fission fragments
const FF_RATIO: f64 = 0.54;

/// Enum to represent all possible states of a particle.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Live,
    Dead,
    Fissile,
}

/// A Particle represents a proton, neutron, or atom with a charge, radius, position
/// represented by x,y and velocity/direction represented by dx,dy.
/// Radius also acts a simplified proxy for mass for calculations.
#[derive(Debug, Clone)]
pub struct Particle {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    radius: f64,
    charge: i8,
    status: Status,
}

impl Particle {
    pub fn new(x: f64, y: f64, dx: f64, dy: f64, radius: f64, charge: i8, status: Status) -> Self {
        Particle {
            x,
            y,
            dx,
            dy,
            radius,
            charge,
            status,
        }
    }

    /// Uses the charge of a particle to return its color
    /// for rendering with ratatui so that charges can be
    /// differentiated, and make it more visually interesting.
    pub fn get_color(&self) -> ratatui::style::Color {
        match self.charge {
            ..-1 => ratatui::style::Color::Red,
            -1..0 => ratatui::style::Color::White,
            0..1 => ratatui::style::Color::LightCyan,
            1.. => ratatui::style::Color::Blue,
        }
    }

    /// Updates the particle's position based on its velocity (dx and dy)
    /// and the time elapsed (dt).  Width and height are the boundaries
    /// of the active area.
    pub fn update_position(&mut self, dt: f64, width: f64, height: f64) {
        // update x and y coordinates
        self.x += self.dx * dt;
        self.y += self.dy * dt;

        // make particles bounce off left/right walls, and
        // clip positions to the active area.
        if self.x <= self.radius {
            self.x = self.radius;
            self.dx = self.dx.abs();
        } else if self.x >= width - self.radius {
            self.x = width - self.radius;
            self.dx = -self.dx.abs();
        }

        // make particles bounce off bottom/top walls, and
        // clip positions to the active area.
        if self.y <= self.radius {
            self.y = self.radius;
            self.dy = self.dy.abs();
        } else if self.y >= height - self.radius {
            self.y = height - self.radius;
            self.dy = -self.dy.abs();
        }
    }

    /// Returns the amount of 'mass' that should be contained
    /// in the fission fragments when a particle splits, based
    /// on the radius of the fissioning particle.
    pub fn get_ff_total(&self) -> f64 {
        FF_RATIO * self.radius
    }

    /// Returns the radius of a new fission fragment caused from fission of
    /// the particle, based on the number of fission fragments and a
    /// randomized multiplier that adds noise.
    pub fn get_ff_radius(&self, num_ffs: i32) -> f64 {
        let mut rng = rand::rng();
        let rand_ratio = rng.random_range(0.5..1.5);
        self.radius / num_ffs as f64 * rand_ratio
    }

    /// Returns a random (x, y) location within the radius of the current
    /// particle.  Used to get a random location for a fission fragment
    /// to appear upon fissioning of the current particle.
    pub fn get_ff_loc(&self) -> (f64, f64) {
        let mut rng = rand::rng();
        let rand_x = rng.random_range(-self.radius..self.radius);
        let rand_y = rng.random_range(-self.radius..self.radius);
        (self.x + rand_x, self.y + rand_y)
    }

    /// Returns true if the particle should be removed
    /// from the active area's particle list.
    pub fn is_dead(&self) -> bool {
        self.status == Status::Dead
    }

    /// Returns true if the particle is ready to undergo fission.
    pub fn is_fissile(&self) -> bool {
        self.status == Status::Fissile
    }

    /// Mark the absorbed particle for removal by setting status to Dead,
    /// Set radius -1.0 and position to be off screen, to limit possibility of
    /// further interactions before getting removed from the active area.
    pub fn mark_for_removal(&mut self) {
        self.radius = -1.0;
        self.x = -20.0;
        self.status = Status::Dead;
    }

    /// Renders the particle as a colored circle using ratatui,
    /// using the particle charge to determine the color.
    pub fn render(&self, ctx: &mut ratatui::widgets::canvas::Context) {
        ctx.draw(&ratatui::widgets::canvas::Circle {
            x: self.x,
            y: self.y,
            radius: self.radius,
            color: self.get_color(),
        });
    }

    /// Checks if a particle collides with the active particle.
    /// If they are in collision range, calculates the normal vector
    /// of the collision, and determines the type of collision
    /// that should occur.  If particles are not in collision range,
    /// simply returns early and does not alter either particle.
    pub fn collide(&mut self, p1: &mut Particle) {
        // calculate distance between particles
        let delta_x = self.x - p1.x;
        let delta_y = self.y - p1.y;
        let distance = delta_x.hypot(delta_y);

        // sum of the radii is distance between centerpoints
        // at which the particles should collide
        let min_distance = p1.radius + self.radius;

        // distance should never reach zero except in edge cases
        // like spawning two particles in identical locations, condition
        // is added to ensure never a divide by zero possibility.
        // if distance >= min_distance, no collision occurs.
        if distance == 0.0 || distance >= min_distance {
            return;
        }

        let normal_x = delta_x / distance;
        let normal_y = delta_y / distance;

        // separate any overlapping particles.
        // needed for slow moving particles as well as separating
        // particles that start out in overlapping positions.
        let overlap = min_distance - distance;
        p1.x -= normal_x * overlap / 2.0;
        p1.y -= normal_y * overlap / 2.0;
        self.x += normal_x * overlap / 2.0;
        self.y += normal_y * overlap / 2.0;

        // determine which form of particle interaction should occur
        if (self.radius - p1.radius).abs() >= RADIUS_THRESHOLD
            && (p1.dx.abs() + p1.dy.abs()) >= VEL_THRESHOLD
        {
            self.absorb(p1, normal_x, normal_y);
        } else {
            self.collide_elastic(p1, normal_x, normal_y);
        }
    }

    /// Calculates the relative speed based on the particles current velocity
    /// values and the normal vector.  Updates the particle's velocity for an
    /// elastic collision, using radius as a proxy for particle mass (larger radius
    /// corresponds to less effect on velocity from the collision).
    fn collide_elastic(&mut self, p1: &mut Particle, normal_x: f64, normal_y: f64) {
        // Exchange velocity components along the collision normal.
        let relative_speed = (self.dx - p1.dx) * normal_x + (self.dy - p1.dy) * normal_y;
        if relative_speed < 0.0 {
            p1.dx += relative_speed * normal_x / p1.radius;
            p1.dy += relative_speed * normal_y / p1.radius;
            self.dx -= relative_speed * normal_x / self.radius;
            self.dy -= relative_speed * normal_y / self.radius;
        }
    }

    /// Makes the self particle absorb p1 particle.  Updates the velocity based on
    /// the normal vector, and adds the radius and charge of p1 to the particle.
    /// Marks p1 for removal from the active area, then additionally marks a
    /// particle as Fissile if it is large enough to split.
    fn absorb(&mut self, p1: &mut Particle, normal_x: f64, normal_y: f64) {
        // update velocity of the absorbing particle, similar to a elastic collision
        let relative_speed = (self.dx - p1.dx) * normal_x + (self.dy - p1.dy) * normal_y;
        if relative_speed < 0.0 {
            self.dx -= relative_speed * normal_x * (1.0 / self.radius);
            self.dy -= relative_speed * normal_y * (1.0 / self.radius);
        }
        // update charge and radius based on absorbed particle
        self.charge += p1.charge;
        self.radius += p1.radius / 2.0 * PI;

        p1.mark_for_removal();

        if self.radius > SPLIT_THRESHOLD {
            // must mark as fissile so that Area can handle
            // adding fission fragments to active area
            self.status = Status::Fissile;
        }
    }

    /// Fissions, or splits, the current particle into several fission fragments
    /// and neutrons.  The new particles will get random locations within the
    /// area of the original particle.  The current particle gets marked for
    /// removal once it splits via assigning the Dead status.
    /// Returns a Vec of the generated particles.
    pub fn fission(&mut self) -> Vec<Particle> {
        let mut rng = rand::rng();
        let mut ffs = Vec::new();
        // ff_total_radius will track the 'remaining mass' that needs
        // to be converted from the fissioning particle to its fragments
        let mut ff_total_radius = self.get_ff_total();
        let num_ffs: i32 = rng.random_range(2..4);

        // loop to create fission fragments, uses exactly FF_RATIO of the total radius
        // that needs to be converted from the fissioning particle.
        while ff_total_radius > 0.0 {
            // calculate radius to use for current fragment, subtract it from the total
            let ff_radius = ff_total_radius.min(self.get_ff_radius(num_ffs));
            ff_total_radius -= ff_radius;

            // create a new fission fragment, add it to vector
            let (x, y) = self.get_ff_loc();
            let ff = Particle::new(
                x,                               //x position
                y,                               //y position
                rng.random_range(-100.0..100.0), //dx velocity
                rng.random_range(-100.0..100.0), //dy velocity
                ff_radius,                       //radius
                rng.random_range(-2..2),         //charge
                Status::Live,                    //particle status
            );
            // create a smaller particle representing a neutron
            // along with each fission fragment
            let (x, y) = self.get_ff_loc();
            let neutron = Particle::new(
                x,                               //x position
                y,                               //y position
                rng.random_range(-100.0..100.0), //dx velocity
                rng.random_range(-100.0..100.0), //dy velocity
                rng.random_range(0.5..0.9),      //radius
                0,                               //charge
                Status::Live,                    //particle status
            );
            ffs.push(ff);
            ffs.push(neutron);
        }
        self.mark_for_removal();
        ffs
    }
}

// Unit tests for Particle functions
#[cfg(test)]
mod tests {
    use super::*;

    fn particle(x: f64, y: f64, dx: f64, dy: f64, radius: f64) -> Particle {
        Particle::new(x, y, dx, dy, radius, 1, Status::Live)
    }

    #[test]
    fn update_position_moves_particle() {
        let mut p = particle(10.0, 20.0, 2.0, -3.0, 1.0);

        p.update_position(2.0, 100.0, 100.0);

        assert_eq!((p.x, p.y), (14.0, 14.0));
    }

    #[test]
    fn update_position_bounces_off_left_wall() {
        let mut p = particle(2.0, 10.0, -5.0, 0.0, 1.0);

        p.update_position(1.0, 100.0, 100.0);

        assert_eq!(p.x, p.radius);
        assert_eq!(p.dx, 5.0);
    }

    #[test]
    fn mark_for_removal_sets_dead_status() {
        let mut p = particle(10.0, 10.0, 0.0, 0.0, 2.0);

        p.mark_for_removal();

        assert!(p.is_dead());
        assert_eq!(p.radius, -1.0);
        assert_eq!(p.x, -20.0);
    }

    #[test]
    fn fission_returns_fragments_and_marks_original_dead() {
        let original_radius = 20.0;
        let mut p = particle(50.0, 50.0, 0.0, 0.0, original_radius);

        let fragments = p.fission();

        assert!(p.is_dead());
        assert!(fragments.len() >= 2);
        assert_eq!(fragments.len() % 2, 0);

        let fission_radius_sum: f64 = fragments
            .iter()
            .step_by(2)
            .map(|fragment| fragment.radius)
            .sum();

        let expected = FF_RATIO * original_radius;
        assert!((fission_radius_sum - expected).abs() < 1e-9);

        for neutron in fragments.iter().skip(1).step_by(2) {
            assert_eq!(neutron.charge, 0);
            assert!((0.5..0.9).contains(&neutron.radius));
        }
    }
}
