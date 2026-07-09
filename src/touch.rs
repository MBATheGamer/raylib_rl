pub struct Touch;

impl Touch {
  pub const fn new() -> Self {
    return Self;
  }

  pub fn get_point_count(&self) -> i32 {
    return unsafe { crate::ffi::GetTouchPointCount() };
  }
}
