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

pub struct MouseController {
    enigo: Enigo,
    center_x: f64,
    center_y: f64,
    radius: f64,
    speed: f64,
    angle: f64,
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
        })
    }

    pub fn update(&mut self, delta_seconds: f64) -> Result<(), MouseError> {
        self.angle += self.speed * delta_seconds;

        if self.angle >= std::f64::consts::TAU {
            self.angle -= std::f64::consts::TAU;
        }

        let x = self.center_x + self.radius * self.angle.cos();
        let y = self.center_y + self.radius * self.angle.sin();

        self.enigo
            .move_mouse(x as i32, y as i32, Coordinate::Abs)
            .map_err(convert_error)?;

        Ok(())
    }

    pub fn angle(&self) -> f64 {
        self.angle
    }
}
