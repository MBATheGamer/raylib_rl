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
    collision.normal *= 2.01;
    collision.normal /= bounding_box.max - bounding_box.min;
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

  /// Get collision info between ray and sphere
  pub fn intersect_sphere(
    self,
    sphere: crate::sphere::Sphere,
  ) -> crate::ray_collision::RayCollision {
    let ray_sphere_pos = sphere.center_pos - self.position;
    let vector = ray_sphere_pos.dot_product(self.direction);
    let distance_to_center = ray_sphere_pos.length();
    let d =
      sphere.radius * sphere.radius - (distance_to_center * distance_to_center - vector * vector);

    // Check if the ray's line intersects with the sphere
    if d >= 0.0 {
      // Check if ray origin is inside the sphere to calculate the correct collision point
      let (point, normal, hit_distance) = if distance_to_center < sphere.radius {
        let hit_distance = vector + d.sqrt();

        // Calculate collision point
        let point = self.position + self.direction * hit_distance;

        // Calculate collision normal (pointing outwards)
        let normal = -(point - sphere.center_pos).normalize();

        (point, normal, hit_distance)
      } else {
        let hit_distance = vector - d.sqrt();

        // Calculate collision point
        let point = self.position + self.direction * hit_distance;

        // Calculate collision normal (pointing inwards)
        let normal = (point - sphere.center_pos).normalize();

        (point, normal, hit_distance)
      };

      if hit_distance >= 0.0 {
        return crate::ray_collision::RayCollision {
          hit: true,
          point,
          normal,
          distance: hit_distance,
        };
      }
    }

    return crate::ray_collision::RayCollision::default();
  }

  /// Get collision info between ray and mesh
  pub fn intersect_mesh(
    self,
    mesh: crate::ffi::Mesh,
    transform: crate::matrix::Matrix,
  ) -> crate::ray_collision::RayCollision {
    let mut collision = crate::ray_collision::RayCollision::default();

    // Check if mesh vertex data on CPU for testing
    if !mesh.vertices.is_null() {
      let triangle_count = mesh.triangle_count;

      // Test against all triangles in mesh
      let vertdata = mesh.vertices as *mut crate::vector3::Vector3;

      for i in 0..triangle_count as usize {
        let (mut a, mut b, mut c) = if !mesh.indices.is_null() {
          (
            unsafe { *vertdata.add(*mesh.indices.add(i * 3 + 0).cast()) },
            unsafe { *vertdata.add(*mesh.indices.add(i * 3 + 1).cast()) },
            unsafe { *vertdata.add(*mesh.indices.add(i * 3 + 2).cast()) },
          )
        } else {
          (
            unsafe { *vertdata.add(i * 3 + 0) },
            unsafe { *vertdata.add(i * 3 + 1) },
            unsafe { *vertdata.add(i * 3 + 2) },
          )
        };

        a = a.transform(transform);
        b = b.transform(transform);
        c = c.transform(transform);

        let tri_hit_info = self.intersect_triangle(a, b, c);

        if tri_hit_info.hit {
          // Save the closest hit triangle
          if !collision.hit || collision.distance > tri_hit_info.distance {
            collision = tri_hit_info;
          }
        }
      }
    }

    return collision;
  }

  /// Get collision info between ray and triangle
  pub fn intersect_triangle(
    self,
    p1: crate::vector3::Vector3,
    p2: crate::vector3::Vector3,
    p3: crate::vector3::Vector3,
  ) -> crate::ray_collision::RayCollision {
    // let mut collision = crate::ray_collision::RayCollision::default();

    // Find vectors for two edges sharing V1
    let edge1 = p2 - p1;
    let edge2 = p3 - p1;

    // Begin calculating determinant - also used to calculate u parameter
    let p = self.direction.cross_product(edge2);

    // If determinant is near zero, ray lies in plane of triangle or ray is parallel to plane of triangle
    let det = edge1.dot_product(p);

    // Avoid culling!
    if det > -f32::EPSILON && det < f32::EPSILON {
      return crate::ray_collision::RayCollision::default();
    }

    let inv_det = 1.0 / det;

    // Calculate distance from V1 to ray origin
    let tv = self.position - p1;

    // Calculate u parameter and test bound
    let u = tv.dot_product(p) * inv_det;

    // The intersection lies outside the triangle
    if u < 0.0 || u > 1.0 {
      return crate::ray_collision::RayCollision::default();
    }

    // Prepare to test v parameter
    let q = tv.cross_product(edge1);

    // Calculate V parameter and test bound
    let v = self.direction.dot_product(q) * inv_det;

    // The intersection lies outside the triangle
    if v < 0.0 || u + v > 1.0 {
      return crate::ray_collision::RayCollision::default();
    }

    let t = edge2.dot_product(q) * inv_det;

    if t > f32::EPSILON {
      // Ray hit, get hit point and normal
      return crate::ray_collision::RayCollision {
        hit: true,
        distance: t,
        normal: edge1.cross_product(edge2).normalize(),
        point: self.position + self.direction.scale(t),
      };
    }

    return crate::ray_collision::RayCollision::default();
  }

  /// Get collision info between ray and quad
  pub fn intersect_quad(
    self,
    p1: crate::vector3::Vector3,
    p2: crate::vector3::Vector3,
    p3: crate::vector3::Vector3,
    p4: crate::vector3::Vector3,
  ) -> crate::ray_collision::RayCollision {
    let mut collision = self.intersect_triangle(p1, p2, p4);

    if !collision.hit {
      collision = self.intersect_triangle(p2, p3, p4);
    }

    return collision;
  }

  /// Draw a ray line
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawRay(*self, color) };
  }
}
