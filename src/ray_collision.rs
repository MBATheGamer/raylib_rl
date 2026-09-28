use crate::vector3::Vector3;

#[repr(C)]
pub struct RayCollision {
  pub hit: bool,
  pub distance: f32,
  pub point: Vector3,
  pub normal: Vector3,
}

impl Default for RayCollision {
  fn default() -> RayCollision {
    RayCollision {
      hit: false,
      distance: 0.0,
      point: Vector3::zero(),
      normal: Vector3::zero(),
    }
  }
}
