#[repr(C)]
#[derive(Clone, Copy)]
/// Camera2D, defines position/orientation in 2d space
pub struct Camera2D {
  /// Camera offset (screen space offset from window origin, unscaled by DPI, real pixel size)
  pub offset: crate::prelude::Vector2,

  /// Camera target (world space target point that is mapped to screen space offset)
  pub target: crate::prelude::Vector2,

  /// Camera rotation in degrees (pivots around target)
  pub rotation: std::ffi::c_float,

  /// Camera zoom (scaling around target), must not be set to 0, set to 1.0f for no scale
  pub zoom: std::ffi::c_float,
}

impl Camera2D {
  /// Camera2D constructor
  pub const fn new(
    offset: crate::prelude::Vector2,
    target: crate::prelude::Vector2,
    rotation: f32,
    zoom: f32,
  ) -> Camera2D {
    return Camera2D {
      offset,
      target,
      rotation,
      zoom,
    };
  }

  /// 2D mode with custom camera (2D)
  pub fn draw_mode<Fn: FnOnce()>(&self, fun: Fn) {
    // BeginMode2D(self)
    unsafe { crate::ffi::rlDrawRenderBatchActive() }; // Update and draw internal render batch

    unsafe { crate::ffi::rlLoadIdentity() }; // Reset current matrix (modelview)

    // Apply 2d camera transformation to modelview
    unsafe { crate::ffi::rlMultMatrixf(self.matrix().to_array().as_ptr()) };

    fun();

    unsafe { crate::ffi::EndMode2D() };
  }

  /// Get world space position for a 2d camera screen space position
  pub fn screen_to_world(&self, position: crate::prelude::Vector2) -> crate::prelude::Vector2 {
    return unsafe { crate::ffi::GetScreenToWorld2D(position, *self) };
  }

  /// Get screen space position for a 2d camera world space position
  pub fn world_to_screen(&self, position: crate::prelude::Vector2) -> crate::prelude::Vector2 {
    return unsafe { crate::ffi::GetWorldToScreen2D(position, *self) };
  }

  /// Get camera 2D transform matrix
  pub fn matrix(&self) -> crate::prelude::Matrix {
    // The camera in world-space is set by
    //   1. Move it to target
    //   2. Rotate by -rotation and scale by (1/zoom)
    //      When setting higher scale, it's more intuitive for the world to become
    //      bigger (= camera become smaller), not for the camera getting bigger,
    //      hence the invert. Same deal with rotation
    //   3. Move it by (-offset);
    //      Offset defines target transform relative to screen, but since
    //      effectively "moving" screen (camera) it needs to be moved into
    //      opposite direction (inverse transform)

    // Having camera transform in world-space, inverse of it gives the modelview
    // transform Since (A*B*C)' = C'*B'*A', the modelview is
    //   1. Move to offset
    //   2. Rotate and Scale
    //   3. Move by -target
    let mat_origin = crate::prelude::Matrix::translate(-self.target.x, -self.target.y, 0.0);
    let mat_rotation = crate::prelude::Matrix::rotate(
      crate::prelude::Vector3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
      },
      self.rotation.to_radians(),
    );
    let mat_scale = crate::prelude::Matrix::scale(self.zoom, self.zoom, 1.0);
    let mat_translation = crate::prelude::Matrix::translate(self.offset.x, self.offset.y, 0.0);

    return (mat_origin * (mat_scale * mat_rotation)) * mat_translation;
  }
}

impl Default for Camera2D {
  fn default() -> Camera2D {
    return Camera2D {
      offset: crate::prelude::Vector2::zero(),
      target: crate::prelude::Vector2::zero(),
      rotation: 0.0,
      zoom: 0.0,
    };
  }
}
