use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;

use crate::mouse::{MouseController, MouseError, convert_io_error};
use crate::ui;

const TICK_RATE_IN_MS: u64 = 1000;

pub struct App {
    mouse: MouseController,
    end_time: Option<Instant>,
}

impl App {
    pub fn new(radius: i32, timeout: Option<Duration>) -> Result<Self, MouseError> {
        let mouse = MouseController::new(radius)?;
        let end_time = timeout.map(|duration| Instant::now() + duration);

        Ok(Self { mouse, end_time })
    }

    fn remaining_duration(&self) -> Option<Duration> {
        self.end_time
            .map(|end_time| end_time.saturating_duration_since(Instant::now()))
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), MouseError> {
        let tick_rate = Duration::from_millis(TICK_RATE_IN_MS);
        let mut last_tick = Instant::now();
        let remaining_duration = self.remaining_duration();

        terminal
            .draw(|frame| ui::render(frame, remaining_duration))
            .map_err(convert_io_error)?;

        loop {
            if let Some(end_time) = self.end_time
                && Instant::now() >= end_time
            {
                break;
            }

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());

            if event::poll(timeout).map_err(convert_io_error)? {
                match event::read().map_err(convert_io_error)? {
                    Event::Key(key)
                        if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') =>
                    {
                        break;
                    }
                    Event::Resize(_, _) => {
                        let remaining_duration = self.remaining_duration();
                        terminal
                            .draw(|frame| ui::render(frame, remaining_duration))
                            .map_err(convert_io_error)?;
                    }
                    _ => {}
                }
            }

            if last_tick.elapsed() >= tick_rate {
                let was_manually_moved = self.mouse.update()?;

                if was_manually_moved {
                    break;
                }

                let remaining_duration = self.remaining_duration();
                if remaining_duration.is_some() {
                    terminal
                        .draw(|frame| ui::render(frame, remaining_duration))
                        .map_err(convert_io_error)?;
                }

                last_tick = Instant::now();
            }
        }

        Ok(())
    }
}
