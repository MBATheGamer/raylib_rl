use crate::vector3::Vector3;

#[repr(C)]
pub struct RayCollision {
  hit: bool,
  distance: f32,
  point: Vector3,
  normal: Vector3,
}

impl Default for RayCollision {
  fn default() -> Self {
    Self {
      hit: false,
      distance: 0.0,
      point: Vector3::zero(),
      normal: Vector3::zero(),
    }
  }
}
