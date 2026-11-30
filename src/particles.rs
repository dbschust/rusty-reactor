//! Rusty Reactor
//! Daniel Schuster 2026

const HEIGHT: usize = 30;
const WIDTH: usize = 80;

/// A Paricle represents a proton, neutron, or atom with a charge, size, position
/// represented by x,y and velocity/direction represented by dx,dy.
#[derive(Debug, Clone, Copy)]
pub struct Particle {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    size: f64,
    charge: i8,
}

impl Particle {
    pub fn new(x: f64, y: f64, dx: f64, dy: f64, size: f64, charge: i8) -> Particle {
        Particle {
            x,
            y,
            dx,
            dy,
            size,
            charge,
        }
    }

    pub fn get_pos(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    pub fn get_size(&self) -> f64 {
        self.size
    }
}

/// Area represents the region in which particles will interact
/// with each other.
#[derive(Debug, Clone)]
pub struct Area {
    height: usize,
    width: usize,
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

    pub fn update_state(&mut self, dt: f64) {
        // integrate motion and bounce from the walls.
        for p in self.particles.iter_mut() {
            p.x += p.dx * dt;
            p.y += p.dy * dt;

            if p.x < p.size {
                p.x = p.size;
                p.dx = p.dx.abs();
            } else if p.x > self.width as f64 - p.size {
                p.x = self.width as f64 - p.size;
                p.dx = -p.dx.abs();
            }

            if p.y < p.size {
                p.y = p.size;
                p.dy = p.dy.abs();
            } else if p.y > self.height as f64 - p.size {
                p.y = self.height as f64 - p.size;
                p.dy = -p.dy.abs();
            }
        }

        // Resolve overlapping pairs as elastic collisions
        for i in 0..self.particles.len() {
            for j in (i + 1)..self.particles.len() {
                let (left, right) = self.particles.split_at_mut(j);
                let a = &mut left[i];
                let b = &mut right[0];

                let dx = b.x - a.x;
                let dy = b.y - a.y;
                let distance = dx.hypot(dy);
                let min_distance = a.size + b.size;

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
