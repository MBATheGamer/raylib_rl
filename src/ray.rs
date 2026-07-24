use crate::vector3::Vector3;

#[repr(C)]
pub struct Ray {
  position: Vector3,
  direction: Vector3,
}

impl Ray {
  pub fn new(position: Vector3, direction: Vector3) -> Self {
    return Self {
      position,
      direction,
    };
  }
}
