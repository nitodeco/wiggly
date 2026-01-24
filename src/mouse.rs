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

pub fn convert_io_error<E: std::fmt::Display>(err: E) -> MouseError {
    MouseError::Other(err.to_string())
}

pub const MANUAL_MOVEMENT_THRESHOLD_IN_PX: i32 = 5;
pub const GRACE_PERIOD_IN_MS: u128 = 2000;

pub fn is_permission_error(msg: &str) -> bool {
    msg.contains("permission")
}

pub fn convert_error<E: std::fmt::Display>(err: E) -> MouseError {
    let msg = err.to_string();

    if is_permission_error(&msg) {
        MouseError::PermissionDenied
    } else {
        MouseError::Other(msg)
    }
}

pub fn is_manual_movement(delta_x: i32, delta_y: i32) -> bool {
    delta_x > MANUAL_MOVEMENT_THRESHOLD_IN_PX || delta_y > MANUAL_MOVEMENT_THRESHOLD_IN_PX
}

pub fn calculate_offset(should_move_left: bool, radius: i32) -> i32 {
    if should_move_left { -radius } else { radius }
}

pub fn is_within_grace_period(elapsed_ms: u128) -> bool {
    elapsed_ms < GRACE_PERIOD_IN_MS
}

pub struct MouseController {
    enigo: Enigo,
    center_x: i32,
    center_y: i32,
    radius: i32,
    should_move_left: bool,
    expected_x: i32,
    expected_y: i32,
    created_at: Instant,
}

impl MouseController {
    pub fn new(radius: i32) -> Result<Self, MouseError> {
        let enigo = Enigo::new(&Settings::default()).map_err(convert_error)?;
        let (center_x, center_y) = enigo.location().map_err(convert_error)?;

        Ok(Self {
            enigo,
            center_x,
            center_y,
            radius,
            should_move_left: true,
            expected_x: center_x,
            expected_y: center_y,
            created_at: Instant::now(),
        })
    }

    pub fn update(&mut self) -> Result<bool, MouseError> {
        let (current_x, current_y) = self.enigo.location().map_err(convert_error)?;

        if !is_within_grace_period(self.created_at.elapsed().as_millis()) {
            let delta_x = (current_x - self.expected_x).abs();
            let delta_y = (current_y - self.expected_y).abs();

            if is_manual_movement(delta_x, delta_y) {
                return Ok(true);
            }
        }

        let offset = calculate_offset(self.should_move_left, self.radius);
        self.expected_x = self.center_x + offset;
        self.expected_y = self.center_y;
        self.should_move_left = !self.should_move_left;

        self.enigo
            .move_mouse(self.expected_x, self.expected_y, Coordinate::Abs)
            .map_err(convert_error)?;

        Ok(false)
    }
}
