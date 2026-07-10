use crate::prelude::Vector2;

pub struct Touch;

impl Touch {
  pub fn get_point_count() -> i32 {
    return unsafe { crate::ffi::GetTouchPointCount() };
  }

  pub fn get_position(index: i32) -> Vector2<f32> {
    return unsafe { crate::ffi::GetTouchPosition(index) };
  }
}
