//! Rusty Reactor
//! Daniel Schuster 2026

use color_eyre::Result;
use crossterm;
use ratatui;

mod particles;
use crate::particles::*;

fn main() -> Result<()> {
    // create active area with some random particles
    let mut area = Area::new();
    area.add_particles_random(20);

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
    let block = ratatui::widgets::Block::bordered().title(" Rusty Reactor (press q to exit) ");
    let mut last = std::time::Instant::now();

    loop {
        // get time differential since last loop as dt and update particle positions
        let dt = last.elapsed().as_secs_f64().min(0.05);
        area.update_state(dt);
        // mark last as current time to use in dt calculation for next iteration
        last = std::time::Instant::now();

        // draw points on screen corresponding to particles
        // terminal.draw(render)?;
        terminal.draw(|frame| {
            let canvas = ratatui::widgets::canvas::Canvas::default()
                .block(block.clone())
                .x_bounds([0.0, WIDTH])
                .y_bounds([0.0, HEIGHT])
                .paint(|ctx| {
                    for p in &area.particles {
                        let (x, y) = p.get_pos();
                        ctx.draw(&ratatui::widgets::canvas::Circle {
                            x,
                            y,
                            radius: p.get_radius(),
                            color: p.get_color(),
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

