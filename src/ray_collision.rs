#[derive(Clone, Copy)]
/// RayCollision, ray hit information
pub struct RayCollision {
  /// Did the ray hit something?
  pub hit: bool,

  /// Distance to the nearest hit
  pub distance: f32,

  /// Point of the nearest hit
  pub point: crate::vector3::Vector3,

  /// Surface normal of hit
  pub normal: crate::vector3::Vector3,
}

impl Default for RayCollision {
  fn default() -> RayCollision {
    RayCollision {
      hit: false,
      distance: 0.0,
      point: crate::vector3::Vector3::zero(),
      normal: crate::vector3::Vector3::zero(),
    }
  }
}
