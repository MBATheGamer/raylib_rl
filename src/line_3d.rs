use crate::vector3::Vector3;

#[derive(Clone, Copy)]
pub struct Line3D {
  start: Vector3,
  end: Vector3,
}

impl Line3D {
  pub const fn new(start: Vector3, end: Vector3) -> Self {
    return Self { start, end };
  }
}
