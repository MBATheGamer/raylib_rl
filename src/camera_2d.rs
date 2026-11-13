use crate::vector2::Vector2;

#[repr(C)]
#[derive(Clone, Copy)]
/// Camera2D, defines position/orientation in 2d space
pub struct Camera2D {
  /// Camera offset (screen space offset from window origin, unscaled by DPI, real pixel size)
  pub offset: Vector2,

  /// Camera target (world space target point that is mapped to screen space offset)
  pub target: Vector2,

  /// Camera rotation in degrees (pivots around target)
  pub rotation: f32,

  /// Camera zoom (scaling around target), must not be set to 0, set to 1.0f for no scale
  pub zoom: f32,
}

impl Camera2D {
  pub fn new(offset: Vector2, target: Vector2, rotation: f32, zoom: f32) -> Camera2D {
    Camera2D {
      offset,
      target,
      rotation,
      zoom,
    }
  }

  pub fn draw_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginMode2D(*self) };
    fun();
    unsafe { crate::ffi::EndMode2D() };
  }

  pub fn get_screen_to_world(&self, position: Vector2) -> Vector2 {
    unsafe { crate::ffi::GetScreenToWorld2D(position, *self) }
  }

  pub fn get_world_to_screen(&self, position: Vector2) -> Vector2 {
    unsafe { crate::ffi::GetWorldToScreen2D(position, *self) }
  }
}

impl Default for Camera2D {
  fn default() -> Camera2D {
    Camera2D {
      offset: Vector2::zero(),
      target: Vector2::zero(),
      rotation: 0.0,
      zoom: 0.0,
    }
  }
}
