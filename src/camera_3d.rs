use crate::{
  camera_mode::CameraMode, camera_projection::CameraProjection, color::Color, matrix::Matrix,
  ray::Ray, rectangle::Rectangle, texture::Texture, vector2::Vector2, vector3::Vector3,
};

#[repr(C)]
#[derive(Clone, Copy)]
/// Camera, defines position/orientation in 3d space
pub struct Camera3D {
  /// Camera position
  pub position: Vector3,

  /// Camera target it looks-at
  pub target: Vector3,

  /// Camera up vector (rotation over its axis)
  pub up: Vector3,

  /// Camera field-of-view aperture in Y (degrees) in perspective, used as near plane height in world units in orthographic
  pub fovy: f32,

  /// Camera projection: CameraProjection::Perspective or CameraProjection::Orthographic
  pub projection: CameraProjection,
}

impl Camera3D {
  const CAMERA_CULL_DISTANCE_NEAR: f64 = 0.05;
  const CAMERA_CULL_DISTANCE_FAR: f64 = 4000.0;

  pub const fn new(
    position: Vector3,
    target: Vector3,
    up: Vector3,
    fovy: f32,
    projection: CameraProjection,
  ) -> Camera3D {
    Camera3D {
      position,
      target,
      up,
      fovy,
      projection,
    }
  }

  /// Returns the cameras forward vector (normalized)
  pub fn forward(&self) -> Vector3 {
    return (self.target - self.position).normalize();
  }

  /// Returns the cameras up vector (normalized)
  /// Note: The up vector might not be perpendicular to the forward vector
  pub fn up(&self) -> Vector3 {
    return self.up.normalize();
  }

  /// Returns the cameras right vector (normalized)
  pub fn right(&self) -> Vector3 {
    let forward = (self.target - self.position).normalize();
    let up = self.up.normalize();

    return forward.cross_product(up).normalize();
  }

  /// Moves the camera in its forward direction
  pub fn move_forward(&mut self, distance: f32, move_in_world_plane: bool) {
    let mut forward = (self.target - self.position).normalize();

    if move_in_world_plane {
      // Project vector onto world plane (the plane defined by the up vector)
      if self.up.z.abs() > 0.7071 {
        forward.z = 0.0;
      } else if self.up.x.abs() > 0.7071 {
        forward.x = 0.0;
      } else {
        forward.y = 0.0;
      }

      forward = forward.normalize();
    }

    // Scale by distance
    forward *= distance;

    // Move position and target
    self.position += forward;
    self.target += forward;
  }

  /// Moves the camera in its up direction
  pub fn move_up(&mut self, distance: f32) {
    let mut up = self.up.normalize();

    // Scale by distance
    up *= distance;

    // Move position and target
    self.position += up;
    self.target += up;
  }

  /// Moves the camera target in its current right direction
  pub fn move_right(&mut self, distance: f32, move_in_world_plane: bool) {
    let mut right = self.right();

    if move_in_world_plane {
      // Project vector onto world plane (the plane defined by the up vector)
      if self.up.z.abs() > 0.7071 {
        right.z = 0.0;
      } else if self.up.x.abs() > 0.7071 {
        right.x = 0.0;
      } else {
        right.y = 0.0;
      }

      right = right.normalize();
    }

    // Scale by distance
    right *= distance;

    // Move position and target
    self.position += right;
    self.target += right;
  }

  /// Moves the camera position closer/farther to/from the camera target
  pub fn move_to_target(&mut self, delta: f32) {
    let mut distance = self.position.distance(self.target);

    // Apply delta
    distance += delta;

    // Distance must be greater than 0
    if distance <= 0.0 {
      distance = 0.001;
    }

    // Set new distance by moving the position along the forward vector
    let forward = (self.target - self.position).normalize();
    self.position = self.target + (forward * -distance);
  }

  /// Rotates the camera around its up vector
  /// Yaw is "looking left and right"
  /// If rotateAroundTarget is false, the camera rotates around its position
  /// Note: angle must be provided in radians
  pub fn yaw(&mut self, angle: f32, rotate_around_target: bool) {
    // Rotation axis
    let up = self.up.normalize();

    // View vector
    let mut target_position = self.target - self.position;

    // Rotate view vector around up axis
    target_position = target_position.rotate_by_axis_angle(up, angle);

    if rotate_around_target {
      // Move position relative to target
      self.position = self.target - target_position;
    } else {
      // rotate around camera.position
      // Move target relative to position
      self.target = self.position + target_position;
    }
  }

  /// Rotates the camera around its right vector, pitch is "looking up and down"
  ///  - lockView prevents camera overrotation (aka "somersaults")
  ///  - rotateAroundTarget defines if rotation is around target or around its position
  ///  - rotateUp rotates the up direction as well (typically only useful in CAMERA_FREE)
  /// NOTE: [angle] must be provided in radians
  pub fn pitch(
    &mut self,
    mut angle: f32,
    lock_view: bool,
    rotate_around_target: bool,
    rotate_up: bool,
  ) {
    // Up direction
    let up = self.up.normalize();

    // View vector
    let mut target_position = self.target - self.position;

    if lock_view {
      // In these camera modes, clamp the Pitch angle
      // to allow only viewing straight up or down

      // Clamp view up
      let mut max_angle_up = up.angle(target_position);
      max_angle_up -= 0.001; // avoid numerical errors
      if angle > max_angle_up {
        angle = max_angle_up;
      }

      // Clamp view down
      let mut max_angle_down = (-up).angle(target_position);
      max_angle_down *= -1.0; // downwards angle is negative
      max_angle_down += 0.001; // avoid numerical errors
      if angle < max_angle_down {
        angle = max_angle_down;
      }
    }

    // Rotation axis
    let right = self.right();

    // Rotate view vector around right axis
    target_position = target_position.rotate_by_axis_angle(right, angle);

    if rotate_around_target {
      // Move position relative to target
      self.position = self.target - target_position;
    } else
    // Rotate around camera.position
    {
      // Move target relative to position
      self.target = self.position + target_position;
    }

    if rotate_up {
      // Rotate up direction around right axis
      self.up = self.up.rotate_by_axis_angle(right, angle);
    }
  }

  /// Rotates the camera around its forward vector
  /// Roll is "turning your head sideways to the left or right"
  /// Note: angle must be provided in radians
  pub fn roll(&mut self, angle: f32) {
    // Rotation axis
    let forward = (self.target - self.position).normalize();

    // Rotate up direction around forward axis
    self.up = self.up.rotate_by_axis_angle(forward, angle);
  }

  /// Returns the camera view matrix
  pub fn view_matrix(&self) -> Matrix {
    return Matrix::look_at(self.position, self.target, self.up);
  }

  /// Returns the camera projection matrix
  pub fn projection_matrix(camera: &Camera3D, aspect: f64) -> Matrix {
    if camera.projection == CameraProjection::Perspective {
      return Matrix::perspective(
        camera.fovy.to_radians() as f64,
        aspect,
        Self::CAMERA_CULL_DISTANCE_NEAR,
        Self::CAMERA_CULL_DISTANCE_FAR,
      );
    } else if camera.projection == CameraProjection::Orthographic {
      let top = camera.fovy as f64 / 2.0;
      let right = top * aspect;

      return Matrix::orthographic(
        -right,
        right,
        -top,
        top,
        Self::CAMERA_CULL_DISTANCE_NEAR,
        Self::CAMERA_CULL_DISTANCE_FAR,
      );
    }

    return Matrix::identity();
  }

  pub fn draw_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginMode3D(*self) };
    fun();
    unsafe { crate::ffi::EndMode3D() };
  }

  pub fn update(&mut self, mode: CameraMode) {
    unsafe { crate::ffi::UpdateCamera(self, mode) };
  }

  pub fn screen_to_world_ray(&self, position: Vector2) -> Ray {
    unsafe { crate::ffi::GetScreenToWorldRay(position, *self) }
  }

  pub fn world_to_screen(&self, position: Vector3) -> Vector2 {
    unsafe { crate::ffi::GetWorldToScreen(position, *self) }
  }

  pub fn matrix(&self) -> Matrix {
    return unsafe { crate::ffi::GetCameraMatrix(*self) };
  }

  pub fn draw_billboard(&self, texture: Texture, position: Vector3, scale: f32, tint: Color) {
    let rec = Rectangle::new(0.0, 0.0, texture.width() as f32, texture.height() as f32);
    let size = Vector2::new(scale * (rec.width / rec.height).abs(), scale);
    let up = Vector3::new(0.0, 1.0, 0.0);

    unsafe {
      crate::ffi::DrawBillboardPro(
        *self,
        texture.raw,
        rec,
        position,
        up,
        size,
        size * 0.5,
        0.0,
        tint,
      )
    };
  }

  pub fn draw_billboard_pro(
    &self,
    texture: Texture,
    source: Rectangle,
    position: Vector3,
    up: Vector3,
    size: Vector2,
    origin: Vector2,
    rotation: f32,
    tint: Color,
  ) {
    unsafe {
      crate::ffi::DrawBillboardPro(
        *self,
        texture.raw,
        source,
        position,
        up,
        size,
        origin,
        rotation,
        tint,
      )
    };
  }
}
