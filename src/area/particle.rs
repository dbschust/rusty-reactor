//! Rusty Reactor
//! Daniel Schuster 2026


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

    /// Renders the particle as a circle using ratatui
    pub fn render(&self, ctx: &mut ratatui::widgets::canvas::Context) {
        ctx.draw(&ratatui::widgets::canvas::Circle {
            x: self.x,
            y: self.y,
            radius: self.radius,
            color: self.get_color(),
        });
    }

    pub fn collide_elastic(&mut self, p1: &mut Particle) {
        // calculate distance between particles
        let delta_x = self.x - p1.x;
        let delta_y = self.y - p1.y;
        let distance = delta_x.hypot(delta_y);

        // sum of the radii is distance between centerpoints
        // at which the particles should collide
        let min_distance = p1.radius + self.radius;

        // distance should never reach zero, but the condition
        // is added to ensure no divide by zero possibility.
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

        // Exchange velocity components along the collision normal.
        let relative_speed = (self.dx - p1.dx) * normal_x + (self.dy - p1.dy) * normal_y;
        if relative_speed < 0.0 {
            p1.dx += relative_speed * normal_x * (1.0 / p1.radius);
            p1.dy += relative_speed * normal_y * (1.0 / p1.radius);
            self.dx -= relative_speed * normal_x * (1.0 / self.radius);
            self.dy -= relative_speed * normal_y * (1.0 / self.radius);
        }
    }
}

