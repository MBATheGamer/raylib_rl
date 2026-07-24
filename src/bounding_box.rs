use crate::vector3::Vector3;

#[repr(C)]
pub struct BoundingBox {
  min: Vector3,
  max: Vector3,
}
