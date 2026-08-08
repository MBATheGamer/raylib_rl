pub struct Random;

impl Random {
  pub fn get_value(min: i32, max: i32) -> i32 {
    return unsafe { crate::ffi::GetRandomValue(min, max) };
  }
}
