#[repr(C)]
#[derive(Clone, Copy)]
/// Ray, ray for raycasting
pub struct Ray {
  /// Ray position (origin)
  pub(crate) position: crate::vector3::Vector3,

  /// Ray direction (normalized)
  pub(crate) direction: crate::vector3::Vector3,
}

impl Ray {
  /// Ray constructor
  pub const fn new(position: crate::vector3::Vector3, direction: crate::vector3::Vector3) -> Ray {
    return Ray {
      position,
      direction,
    };
  }

  /// Get collision info between ray and box
  pub fn collision_box(
    self,
    bounding_box: crate::bounding_box::BoundingBox,
  ) -> crate::ray_collision::RayCollision {
    return unsafe { super::ffi::GetRayCollisionBox(self, bounding_box) };
  }

  /// Draw a ray line
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawRay(*self, color) };
  }
}
