use crate::{color::Color, vector3::Vector3};

#[derive(Clone, Copy)]
pub struct Line3D {
  start: Vector3,
  end: Vector3,
}

impl Line3D {
  pub const fn new(start: Vector3, end: Vector3) -> Self {
    return Self { start, end };
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawLine3D(self.start, self.end, color) };
  }
}
