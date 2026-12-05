use crate::vector3::Vector3;

#[repr(C)]
// BoundingBox
#[derive(Clone, Copy)]
pub struct BoundingBox {
  /// Minimum vertex box-corner
  pub(crate) min: Vector3,

  /// Maximum vertex box-corner
  pub(crate) max: Vector3,
}

impl BoundingBox {
  /// BoundingBox constructor
  pub fn new(min: Vector3, max: Vector3) -> BoundingBox {
    return BoundingBox { min, max };
  }
}
