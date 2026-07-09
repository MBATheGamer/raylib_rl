use crate::prelude::Vector2;

pub struct Touch;

impl Touch {
  pub const fn new() -> Self {
    return Self;
  }

  pub fn get_point_count(&self) -> i32 {
    return unsafe { crate::ffi::GetTouchPointCount() };
  }

  pub fn get_position(&self, index: i32) -> Vector2<f32> {
    return unsafe { crate::ffi::GetTouchPosition(index) };
  }
}
