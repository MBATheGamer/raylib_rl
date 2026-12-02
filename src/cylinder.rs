/// Cylinder struct
#[derive(Clone, Copy)]
pub struct Cylinder {
  pub(crate) position: crate::vector3::Vector3,
  pub(crate) top_radius: f32,
  pub(crate) bottom_radius: f32,
  pub(crate) sides: i32,
}

impl Cylinder {
  /// Cylinder constructor
  pub const fn new(
    position: crate::vector3::Vector3,
    top_radius: f32,
    bottom_radius: f32,
    sides: i32,
  ) -> Cylinder {
    return Cylinder {
      position,
      top_radius,
      bottom_radius,
      sides,
    };
  }
}
