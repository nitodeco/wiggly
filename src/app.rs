use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;

use crate::mouse::{MouseController, MouseError};
use crate::ui;

const TICK_RATE_IN_MS: u64 = 1000;

pub struct App {
    mouse: MouseController,
}

impl App {
    pub fn new(radius: i32) -> Result<Self, MouseError> {
        let mouse = MouseController::new(radius)?;

        Ok(Self { mouse })
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), MouseError> {
        let tick_rate = Duration::from_millis(TICK_RATE_IN_MS);
        let mut last_tick = Instant::now();

        terminal
            .draw(ui::render)
            .map_err(|err| MouseError::Other(err.to_string()))?;

        loop {
            let timeout = tick_rate.saturating_sub(last_tick.elapsed());

            if event::poll(timeout).map_err(|err| MouseError::Other(err.to_string()))? {
                match event::read().map_err(|err| MouseError::Other(err.to_string()))? {
                    Event::Key(key)
                        if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') =>
                    {
                        break;
                    }
                    Event::Resize(_, _) => {
                        terminal
                            .draw(ui::render)
                            .map_err(|err| MouseError::Other(err.to_string()))?;
                    }
                    _ => {}
                }
            }

            if last_tick.elapsed() >= tick_rate {
                let was_manually_moved = self.mouse.update()?;

                if was_manually_moved {
                    break;
                }

                last_tick = Instant::now();
            }
        }

        Ok(())
    }
}
