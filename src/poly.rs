use crate::vector2::Vector2;

pub struct Poly {
  center: Vector2,
  sides: i32,
  radius: f32,
  rotation: f32,
}

impl Poly {
  pub fn new(center: Vector2, sides: i32, radius: f32, rotation: f32) -> Self {
    Self {
      center,
      sides,
      radius,
      rotation,
    }
  }
}
