use crate::vector3::Vector3;

pub struct Cube {
  position: Vector3,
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
}
