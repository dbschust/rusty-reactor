//! Rusty Reactor
//! Daniel Schuster 2026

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

    /// Updates the position of all particles based on the
    /// particles velocity (dx and dy) and the time elapsed (dt).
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

            // make particles bounce off top/bottom walls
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
                let a = &mut left[i];
                let b = &mut right[0];

                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let distance = dx.hypot(dy);
                let min_distance = a.radius + b.radius;

                if distance == 0.0 || distance >= min_distance {
                    continue;
                }

                let nx = dx / distance;
                let ny = dy / distance;

                // Separate the overlapping particles.
                let overlap = min_distance - distance;
                a.x -= nx * overlap / 2.0;
                a.y -= ny * overlap / 2.0;
                b.x += nx * overlap / 2.0;
                b.y += ny * overlap / 2.0;

                // Exchange velocity components along the collision normal.
                let relative_speed = (b.dx - a.dx) * nx + (b.dy - a.dy) * ny;
                if relative_speed < 0.0 {
                    a.dx += relative_speed * nx;
                    a.dy += relative_speed * ny;
                    b.dx -= relative_speed * nx;
                    b.dy -= relative_speed * ny;
                }
            }
        }
    }
}
