use crate::vector2::Vector2;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Camera2D {
  pub offset: Vector2<f32>,
  pub target: Vector2<f32>,
  pub rotation: f32,
  pub zoom: f32,
}

impl Camera2D {
  pub fn new(offset: Vector2<f32>, target: Vector2<f32>, rotation: f32, zoom: f32) -> Self {
    return Self {
      offset,
      target,
      rotation,
      zoom,
    };
  }

  pub fn draw_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginMode2D(self.clone()) };
    fun();
    unsafe { crate::ffi::EndMode2D() };
  }
}
