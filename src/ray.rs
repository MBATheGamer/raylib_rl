use crate::{
  bounding_box::BoundingBox, color::Color, ray_collision::RayCollision, vector3::Vector3,
};

#[repr(C)]
#[derive(Clone, Copy)]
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

  pub fn get_collision_box(self, bounding_box: BoundingBox) -> RayCollision {
    return unsafe { super::ffi::GetRayCollisionBox(self, bounding_box) };
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawRay(*self, color) }
  }
}
