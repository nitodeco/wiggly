use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;

use crate::mouse::{MouseController, MouseError};
use crate::ui;

const TICK_RATE_IN_MS: u64 = 24;

pub struct App {
    mouse: MouseController,
}

impl App {
    pub fn new(radius: f64, speed: f64) -> Result<Self, MouseError> {
        let mouse = MouseController::new(radius, speed)?;

        Ok(Self { mouse })
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), MouseError> {
        let tick_rate = Duration::from_millis(TICK_RATE_IN_MS);
        let mut last_tick = Instant::now();

        loop {
            terminal
                .draw(ui::render)
                .map_err(|err| MouseError::Other(err.to_string()))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());

            if event::poll(timeout).map_err(|err| MouseError::Other(err.to_string()))? {
                let event = event::read().map_err(|err| MouseError::Other(err.to_string()))?;

                if let Event::Key(key) = event
                    && key.kind == KeyEventKind::Press
                    && key.code == KeyCode::Char('q')
                {
                    break;
                }
            }

            let elapsed = last_tick.elapsed();

            if elapsed >= tick_rate {
                let was_manually_moved = self.mouse.update(elapsed.as_secs_f64())?;

                if was_manually_moved {
                    break;
                }

                last_tick = Instant::now();
            }
        }

        Ok(())
    }
}
