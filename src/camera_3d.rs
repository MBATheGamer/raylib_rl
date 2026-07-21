use crate::{camera_mode::CameraMode, camera_projection::CameraProjection, vector3::Vector3};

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
  ) -> Self {
    return Self {
      position,
      target,
      up,
      fovy,
      projection,
    };
  }

  pub fn draw_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginMode3D(*self) };
    fun();
    unsafe { crate::ffi::EndMode3D() };
  }

  pub fn update(&mut self, mode: CameraMode) {
    unsafe { crate::ffi::UpdateCamera(self, mode) };
  }

  pub fn camera_yaw(&mut self, angle: f32, rotate_around_target: bool) {
    unsafe { crate::ffi::CameraYaw(self, angle, rotate_around_target) };
  }
}
