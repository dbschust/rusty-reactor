//! Rusty Reactor
//! Daniel Schuster 2026

use color_eyre::Result;
use crossterm;
use ratatui;

mod particles;
use crate::particles::*;

const RADIUS_SCALE: f64 = 0.3;

fn main() -> Result<()> {
    // create example particles, add to active area
    let mut area = Area::new();
    let x1 = Particle::new(20.0, 10.0, 8.0, 3.0, 1.0, 1);
    let x2 = Particle::new(50.0, 15.0, -5.0, -2.0, 1.0, 0);
    let x3 = Particle::new(35.0, 25.0, 2.0, -4.0, 1.0, 1);
    area.add(x1);
    area.add(x2);
    area.add(x3);

    // setup and start ratatui interface loop
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = run(terminal, &mut area);
    ratatui::restore();
    result
}

/// Runs the ratatui loop - updates position of particles, renders them on screen.
/// Loops until exited by keypress of q.
fn run(mut terminal: ratatui::DefaultTerminal, area: &mut Area) -> Result<()> {
    // render a border with the program title and instructions
    let block = ratatui::widgets::Block::bordered().title("Rusty Reactor (press q to exit)");
    let mut last = std::time::Instant::now();

    loop {
        // get time differential since last loop as dt and update particle positions
        let dt = last.elapsed().as_secs_f64().min(0.05);
        let (width, height) = (80.0, 30.0);
        area.update_state(dt);
        // mark last as current time to use in dt calculation for next iteration
        last = std::time::Instant::now();

        // draw points on screen corresponding to particles
        // terminal.draw(render)?;
        terminal.draw(|frame| {
            let canvas = ratatui::widgets::canvas::Canvas::default()
                .block(block.clone())
                .x_bounds([0.0, width])
                .y_bounds([0.0, height])
                .paint(|ctx| {
                    for p in &area.particles {
                        let (new_x, new_y) = p.get_pos();
                        let size = p.get_size();
                        ctx.draw(&ratatui::widgets::canvas::Circle {
                            x: new_x,
                            y: new_y,
                            radius: size * RADIUS_SCALE,
                            color: ratatui::style::Color::Cyan,
                        });
                    }
                });

            frame.render_widget(canvas, frame.area());
        })?;

        // use q key event to exit the program
        if crossterm::event::poll(std::time::Duration::ZERO)?
            && let crossterm::event::Event::Key(key) = crossterm::event::read()?
            && let crossterm::event::KeyCode::Char(x) = key.code
            && x == 'q'
        {
            break;
        }
        // add delay between each rendering update
        std::thread::sleep(std::time::Duration::from_millis(16)); // roughly 60 frames/sec
    }
    Ok(())
}

// fn render(frame: &mut ratatui::Frame) {
// let canvas = ratatui::widgets::canvas::Canvas::default()
//     .block(block.clone())
//     .x_bounds([0.0, width])
//     .y_bounds([0.0, height])
//     .paint(|ctx| {
//         for p in &particles {
//             ctx.draw(&ratatui::widgets::canvas::Circle {
//                 x: p.x,
//                 y: p.y,
//                 radius: p.radius * RADIUS_SCALE,
//                 color: ratatui::style::Color::Cyan,
//             });
//         }
//     });
//
// frame.render_widget(canvas, frame.area());
// }
