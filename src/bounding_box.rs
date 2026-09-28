use crate::vector3::Vector3;

#[repr(C)]
pub struct BoundingBox {
  min: Vector3,
  max: Vector3,
}

impl BoundingBox {
  pub fn new(min: Vector3, max: Vector3) -> BoundingBox {
    BoundingBox { min, max }
  }
}
