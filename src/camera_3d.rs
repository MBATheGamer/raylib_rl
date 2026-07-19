use crate::{camera_projection::CameraProjection, vector3::Vector3};

#[repr(C)]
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
}
