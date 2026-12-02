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
  pub fn intersect_box(
    mut self,
    bounding_box: crate::bounding_box::BoundingBox,
  ) -> crate::ray_collision::RayCollision {
    // return unsafe { super::ffi::GetRayCollisionBox(self, bounding_box) };

    let mut collision = crate::ray_collision::RayCollision::default();

    // NOTE: If ray.position is inside the box, the distance is negative (as if the ray was reversed)
    // Reversing ray.direction will give use the correct result
    let inside_box = (self.position.x > bounding_box.min.x)
      && (self.position.x < bounding_box.max.x)
      && (self.position.y > bounding_box.min.y)
      && (self.position.y < bounding_box.max.y)
      && (self.position.z > bounding_box.min.z)
      && (self.position.z < bounding_box.max.z);

    if inside_box {
      self.direction = -self.direction;
    }

    let mut t = [0.0f32; 11];

    t[8] = 1.0 / self.direction.x;
    t[9] = 1.0 / self.direction.y;
    t[10] = 1.0 / self.direction.z;

    t[0] = (bounding_box.min.x - self.position.x) * t[8];
    t[1] = (bounding_box.max.x - self.position.x) * t[8];
    t[2] = (bounding_box.min.y - self.position.y) * t[9];
    t[3] = (bounding_box.max.y - self.position.y) * t[9];
    t[4] = (bounding_box.min.z - self.position.z) * t[10];
    t[5] = (bounding_box.max.z - self.position.z) * t[10];
    t[6] = t[0].min(t[1]).max(t[2].min(t[3])).max(t[4].min(t[5]));
    t[7] = t[0].max(t[1]).min(t[2].max(t[3])).min(t[4].max(t[5]));

    collision.hit = !((t[7] < 0.0) || (t[6] > t[7]));
    collision.distance = t[6];
    collision.point = self.position + self.direction * collision.distance;

    // Get box center point
    collision.normal = bounding_box.min.lerp(bounding_box.max, 0.5);
    // Get vector center point->hit point
    collision.normal = collision.point - collision.normal;
    // Scale vector to unit cube
    // NOTE: Use an additional .01 to fix numerical errors
    collision.normal = collision.normal * 2.01;
    collision.normal = collision.normal / (bounding_box.max - bounding_box.min);
    // The relevant elements of the vector are now slightly larger than 1.0f (or smaller than -1.0f)
    // and the others are somewhere between -1.0 and 1.0 casting to int is exactly our wanted normal!
    collision.normal.x = collision.normal.x as i32 as f32;
    collision.normal.y = collision.normal.y as i32 as f32;
    collision.normal.z = collision.normal.z as i32 as f32;

    collision.normal = collision.normal.normalize();

    if inside_box {
      // Reset ray.direction
      self.direction = -self.direction;
      // Fix result
      collision.distance *= -1.0;
      collision.normal = -collision.normal;
    }

    return collision;
  }

  /// Draw a ray line
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawRay(*self, color) };
  }
}
