/// Circle3D struct
#[derive(Clone, Copy)]
pub struct Circle3D {
  pub(crate) center: crate::vector3::Vector3,
  pub(crate) radius: f32,
}

impl Circle3D {
  /// Circle3D constructor
  pub const fn new(center: crate::vector3::Vector3, radius: f32) -> Circle3D {
    return Circle3D { center, radius };
  }
}
