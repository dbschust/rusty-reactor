//! Rusty Reactor
//! Daniel Schuster 2026

use rand::RngExt;

// constants for display area size, 16x9 ratio
pub const WIDTH: f64 = 160.0;
pub const HEIGHT: f64 = 90.0;

/// A Particle represents a proton, neutron, or atom with a charge, radius, position
/// represented by x,y and velocity/direction represented by dx,dy.
/// Radius also acts a simplified proxy for mass for calculations.
#[derive(Debug, Clone, Copy)]
pub struct Particle {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    radius: f64,
    charge: i8,
}

impl Particle {
    pub fn new(x: f64, y: f64, dx: f64, dy: f64, radius: f64, charge: i8) -> Particle {
        Particle {
            x,
            y,
            dx,
            dy,
            radius,
            charge,
        }
    }

    pub fn get_pos(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    pub fn get_radius(&self) -> f64 {
        self.radius
    }

    /// Uses the charge of a particle to return its color
    /// for rendering with ratatui.  Negative charges are red,
    /// zero and positive charges are blue, with charges close
    /// to zero being represented by lighter colors.
    pub fn get_color(&self) -> ratatui::style::Color {
        match self.charge {
            ..-1 => ratatui::style::Color::Red,
            -1..0 => ratatui::style::Color::LightRed,
            0..1 => ratatui::style::Color::LightBlue,
            1.. => ratatui::style::Color::Blue,
        }
    }
}

/// Area represents the region in which particles will interact
/// with each other.
#[derive(Debug, Clone)]
pub struct Area {
    height: f64,
    width: f64,
    pub particles: Vec<Particle>,
}

impl Area {
    pub fn new() -> Area {
        Area {
            height: HEIGHT,
            width: WIDTH,
            particles: Vec::new(),
        }
    }

    /// moves an existing nuclide into the board area
    pub fn add(&mut self, particle: Particle) {
        self.particles.push(particle);
    }

    /// Creates num particles with randomized parameters,
    /// and adds them to the active Area.
    pub fn add_particles_random(&mut self, num: i32) {
        let mut rng = rand::rng();
        for _ in 0..num {
            let x = Particle::new(
                rng.random_range(0.0..WIDTH),   //x position
                rng.random_range(0.0..HEIGHT),  //y position
                rng.random_range(-50.0..50.0),  //dx velocity
                rng.random_range(-50.0..50.0),  //dy velocity
                rng.random_range(0.2..5.0),     //radius
                rng.random_range(-2..2),        //charge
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
            // update x and y coordinates
            p.x += p.dx * dt;
            p.y += p.dy * dt;

            // make particles bounce off left/right walls
            if p.x <= p.radius {
                p.dx = p.dx.abs();
            } else if p.x >= self.width - p.radius {
                p.dx = -p.dx.abs();
            }

            // make particles bounce off bottom/top walls
            if p.y <= p.radius {
                p.dy = p.dy.abs();
            } else if p.y >= self.height - p.radius {
                p.dy = -p.dy.abs();
            }
        }
    }

    pub fn update_state(&mut self, dt: f64) {
        self.update_positions(dt);
        // Resolve overlapping pairs as elastic collisions
        for i in 0..self.particles.len() {
            for j in (i + 1)..self.particles.len() {
                let (left, right) = self.particles.split_at_mut(j);
                let p1 = &mut left[i];
                let p2 = &mut right[0];

                // calculate distance between particles
                let delta_x = p2.x - p1.x;
                let delta_y = p2.y - p1.y;
                let distance = delta_x.hypot(delta_y);

                // sum of the radii is distance between centerpoints
                // at which the particles should collide
                let min_distance = p1.radius + p2.radius;

                // distance should never reach zero, but the condition
                // is added to ensure no divide by zero possibility.
                // if distance >= min_distance, no collision occurs.
                if distance == 0.0 || distance >= min_distance {
                    continue;
                }

                let normal_x = delta_x / distance;
                let normal_y = delta_y / distance;

                // separate any overlapping particles.
                // needed for slow moving particles as well as separating
                // particles that start out in overlapping positions.
                let overlap = min_distance - distance;
                p1.x -= normal_x * overlap / 2.0;
                p1.y -= normal_y * overlap / 2.0;
                p2.x += normal_x * overlap / 2.0;
                p2.y += normal_y * overlap / 2.0;

                // Exchange velocity components along the collision normal.
                let relative_speed = (p2.dx - p1.dx) * normal_x + (p2.dy - p1.dy) * normal_y;
                if relative_speed < 0.0 {
                    p1.dx += relative_speed * normal_x * (1.0 / p1.radius);
                    p1.dy += relative_speed * normal_y * (1.0 / p1.radius);
                    p2.dx -= relative_speed * normal_x * (1.0 / p2.radius);
                    p2.dy -= relative_speed * normal_y * (1.0 / p2.radius);
                }
            }
        }
    }
}
