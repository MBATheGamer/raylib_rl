use crate::{color::Color, vector3::Vector3};

pub struct Cube {
  pub position: Vector3,
  width: f32,
  height: f32,
  length: f32,
}

impl Cube {
  pub fn new(position: Vector3, width: f32, height: f32, length: f32) -> Self {
    return Self {
      position,
      width,
      height,
      length,
    };
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawCube(self.position, self.width, self.height, self.length, color) };
  }

  pub fn draw_wires(&self, color: Color) {
    unsafe {
      crate::ffi::DrawCubeWires(self.position, self.width, self.height, self.length, color)
    };
  }
}
