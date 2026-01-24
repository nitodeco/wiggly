use std::time::Instant;

use enigo::{Coordinate, Enigo, Mouse, Settings};

use crate::strings::ERROR_PERMISSION_DENIED;

#[derive(Debug)]
pub enum MouseError {
    PermissionDenied,
    Other(String),
}

impl std::fmt::Display for MouseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PermissionDenied => write!(f, "{ERROR_PERMISSION_DENIED}"),
            Self::Other(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for MouseError {}

fn is_permission_error(msg: &str) -> bool {
    msg.contains("permission")
}

fn convert_error<E: std::fmt::Display>(err: E) -> MouseError {
    let msg = err.to_string();

    if is_permission_error(&msg) {
        MouseError::PermissionDenied
    } else {
        MouseError::Other(msg)
    }
}

const MANUAL_MOVEMENT_THRESHOLD_IN_PX: i32 = 5;
const GRACE_PERIOD_IN_MS: u128 = 500;

pub struct MouseController {
    enigo: Enigo,
    center_x: f64,
    center_y: f64,
    radius: f64,
    speed: f64,
    angle: f64,
    expected_x: i32,
    expected_y: i32,
    created_at: Instant,
}

impl MouseController {
    pub fn new(radius: f64, speed: f64) -> Result<Self, MouseError> {
        let enigo = Enigo::new(&Settings::default()).map_err(convert_error)?;
        let (center_x, center_y) = enigo.location().map_err(convert_error)?;

        Ok(Self {
            enigo,
            center_x: center_x as f64,
            center_y: center_y as f64,
            radius,
            speed,
            angle: 0.0,
            expected_x: center_x,
            expected_y: center_y,
            created_at: Instant::now(),
        })
    }

    pub fn update(&mut self, delta_seconds: f64) -> Result<bool, MouseError> {
        let (current_x, current_y) = self.enigo.location().map_err(convert_error)?;

        let is_within_grace_period = self.created_at.elapsed().as_millis() < GRACE_PERIOD_IN_MS;

        if !is_within_grace_period {
            let delta_x = (current_x - self.expected_x).abs();
            let delta_y = (current_y - self.expected_y).abs();

            if delta_x > MANUAL_MOVEMENT_THRESHOLD_IN_PX
                || delta_y > MANUAL_MOVEMENT_THRESHOLD_IN_PX
            {
                return Ok(true);
            }
        }

        self.angle += self.speed * delta_seconds;

        if self.angle >= std::f64::consts::TAU {
            self.angle -= std::f64::consts::TAU;
        }

        let new_x = self.center_x + self.radius * self.angle.cos();
        let new_y = self.center_y + self.radius * self.angle.sin();

        self.expected_x = new_x as i32;
        self.expected_y = new_y as i32;

        self.enigo
            .move_mouse(self.expected_x, self.expected_y, Coordinate::Abs)
            .map_err(convert_error)?;

        Ok(false)
    }
}
