use crate::{
  bounding_box::BoundingBox, color::Color, ray_collision::RayCollision, vector3::Vector3,
};

#[repr(C)]
#[derive(Clone, Copy)]
/// Ray, ray for raycasting
pub struct Ray {
  /// Ray position (origin)
  pub(crate) position: Vector3,

  /// Ray direction (normalized)
  pub(crate) direction: Vector3,
}

impl Ray {
  pub fn new(position: Vector3, direction: Vector3) -> Ray {
    Ray {
      position,
      direction,
    }
  }

  pub fn get_collision_box(self, bounding_box: BoundingBox) -> RayCollision {
    unsafe { super::ffi::GetRayCollisionBox(self, bounding_box) }
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawRay(*self, color) }
  }
}
