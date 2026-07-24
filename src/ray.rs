use crate::vector3::Vector3;

#[repr(C)]
pub struct Ray {
  position: Vector3,
  direction: Vector3,
}
