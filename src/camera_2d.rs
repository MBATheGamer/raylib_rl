use crate::vector2::Vector2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Camera2D {
  pub offset: Vector2,
  pub target: Vector2,
  pub rotation: f32,
  pub zoom: f32,
}

impl Camera2D {
  pub fn new(offset: Vector2, target: Vector2, rotation: f32, zoom: f32) -> Self {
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

  pub fn get_screen_to_world(&self, position: Vector2) -> Vector2 {
    return unsafe { crate::ffi::GetScreenToWorld2D(position, *self) };
  }

  pub fn get_world_to_screen(&self, position: Vector2) -> Vector2 {
    return unsafe { crate::ffi::GetWorldToScreen2D(position, *self) };
  }
}

impl Default for Camera2D {
  fn default() -> Self {
    Self {
      offset: Vector2::zero(),
      target: Vector2::zero(),
      rotation: 0.0,
      zoom: 0.0,
    }
  }
}
