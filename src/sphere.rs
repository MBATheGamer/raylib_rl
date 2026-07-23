use crate::vector3::Vector3;

pub struct Sphere {
  center_pos: Vector3,
  radius: f32,
}

impl Sphere {
  pub const fn new(center_pos: Vector3, radius: f32) -> Self {
    return Self { center_pos, radius };
  }
}
