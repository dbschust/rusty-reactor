//! Rusty Reactor
//! Daniel Schuster 2026

// threshold above which particles get absorbed
const VEL_THRESHOLD: f64 = 6.0;
// difference between sizes above which particles get absorbed
const RADIUS_THRESHOLD: f64 = 1.0;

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

    /// Uses the charge of a particle to return its color
    /// for rendering with ratatui.  Negative charges are red,
    /// zero and positive charges are blue, with charges close
    /// to zero being represented by lighter colors.
    pub fn get_color(&self) -> ratatui::style::Color {
        match self.charge {
            ..-1 => ratatui::style::Color::Red,
            -1..0 => ratatui::style::Color::LightMagenta,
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

        // make particles bounce off left/right walls
        if self.x <= self.radius {
            self.dx = self.dx.abs();
        } else if self.x >= width - self.radius {
            self.dx = -self.dx.abs();
        }

        // make particles bounce off bottom/top walls
        if self.y <= self.radius {
            self.dy = self.dy.abs();
        } else if self.y >= height - self.radius {
            self.dy = -self.dy.abs();
        }
    }

    pub fn needs_cleaned(&self) -> bool {
        self.radius <= 0.0
    }

    /// Renders the particle as a colored circle using ratatui
    pub fn render(&self, ctx: &mut ratatui::widgets::canvas::Context) {
        ctx.draw(&ratatui::widgets::canvas::Circle {
            x: self.x,
            y: self.y,
            radius: self.radius,
            color: self.get_color(),
        });
    }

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

        if self.radius >= p1.radius + RADIUS_THRESHOLD && p1.dx.abs()+p1.dy.abs() >= VEL_THRESHOLD {
            self.absorb(p1, normal_x, normal_y);
        }
        self.collide_elastic(p1, normal_x, normal_y);
    }

    /// Calculates the relative speed based on the particles current velocity
    /// values and the normal vector.  Updates the particle's velocity for an
    /// elastic collision, using radius as a proxy for particle mass (larger radius
    /// corresponds to less effect on velocity from collision)
    fn collide_elastic(&mut self, p1: &mut Particle, normal_x: f64, normal_y: f64) {
        // Exchange velocity components along the collision normal.
        let relative_speed = (self.dx - p1.dx) * normal_x + (self.dy - p1.dy) * normal_y;
        if relative_speed < 0.0 {
            p1.dx += relative_speed * normal_x * (1.0 / p1.radius);
            p1.dy += relative_speed * normal_y * (1.0 / p1.radius);
            self.dx -= relative_speed * normal_x * (1.0 / self.radius);
            self.dy -= relative_speed * normal_y * (1.0 / self.radius);
        }
    }

    fn absorb(&mut self, p1: &mut Particle, normal_x: f64, normal_y: f64) {
        // update velocity of the absorbing particle, similar to a elastic collision
        let relative_speed = (self.dx - p1.dx) * normal_x + (self.dy - p1.dy) * normal_y;
        if relative_speed < 0.0 {
            self.dx -= relative_speed * normal_x * (1.0 / self.radius);
            self.dy -= relative_speed * normal_y * (1.0 / self.radius);
        }
        // new charge and radius will be sum of the two particles
        self.charge += p1.charge;
        self.radius += p1.radius;

        // mark the absorbed particle for removal by setting radius=-1.0,
        // which should never be the case normally
        p1.radius = -1.0;
        // set position to be off screen, to ensure it doesn't have any
        // further interactions before getting removed from the Area
        p1.x = -20.0;
    }

    fn fission(&mut self) {
        todo!("implement splitting of large particles");
    }

    fn emit(&mut self) {
        todo!("implement emission of a smaller particle when a high energy particle gets absorbed");
    }

}

