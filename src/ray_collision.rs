use crate::vector3::Vector3;

#[repr(C)]
pub struct RayCollision {
  hit: bool,
  distance: f32,
  point: Vector3,
  normal: Vector3,
}
