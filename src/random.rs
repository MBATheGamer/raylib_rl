use std::ops::Index;

pub struct Random {
  sequence: *mut i32,
}

impl Random {
  pub fn get_value(min: i32, max: i32) -> i32 {
    return unsafe { crate::ffi::GetRandomValue(min, max) };
  }

  pub fn load_sequence(count: usize, min: i32, max: i32) -> Random {
    let seq = unsafe { crate::ffi::LoadRandomSequence(count as u32, min, max) };

    return Self { sequence: seq };
  }
}
