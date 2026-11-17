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

  pub fn draw_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginMode3D(*self) };
    fun();
    unsafe { crate::ffi::EndMode3D() };
  }

  pub fn update(&mut self, mode: CameraMode) {
    unsafe { crate::ffi::UpdateCamera(self, mode) };
  }

  pub fn get_screen_to_world_ray(&self, position: Vector2) -> Ray {
    unsafe { crate::ffi::GetScreenToWorldRay(position, *self) }
  }

  pub fn get_world_to_screen(&self, position: Vector3) -> Vector2 {
    unsafe { crate::ffi::GetWorldToScreen(position, *self) }
  }

  pub fn get_matrix(&self) -> Matrix {
    return unsafe { crate::ffi::GetCameraMatrix(*self) };
  }

  pub fn camera_yaw(&mut self, angle: f32, rotate_around_target: bool) {
    unsafe { crate::ffi::CameraYaw(self, angle, rotate_around_target) };
  }

  pub fn camera_pitch(
    &mut self,
    angle: f32,
    lock_view: bool,
    rotate_around_target: bool,
    rotate_up: bool,
  ) {
    unsafe { crate::ffi::CameraPitch(self, angle, lock_view, rotate_around_target, rotate_up) };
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
