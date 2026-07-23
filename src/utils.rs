pub struct Utils;

impl Utils {
  pub fn get_random_value(min: i32, max: i32) -> i32 {
    return unsafe { crate::ffi::GetRandomValue(min, max) };
  }

  pub fn lerp(start: f32, end: f32, amount: f32) -> f32 {
    return start + amount * (end - start);
  }
}
