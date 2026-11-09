use crate::{
  camera_mode::CameraMode, camera_projection::CameraProjection, color::Color, matrix::Matrix,
  ray::Ray, rectangle::Rectangle, texture::Texture, vector2::Vector2, vector3::Vector3,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Camera3D {
  pub position: Vector3,
  pub target: Vector3,
  pub up: Vector3,
  pub fovy: f32,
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
    unsafe { crate::ffi::DrawBillboard(*self, texture, position, scale, tint) }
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
        *self, texture, source, position, up, size, origin, rotation, tint,
      )
    };
  }
}
