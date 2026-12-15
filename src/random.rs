#[derive(Clone)]
/// Random sequence container
pub struct Random {
  sequence: *mut i32,
}

impl Random {
  /// Set the seed for the random number generator
  pub fn set_seed(seed: u32) {
    unsafe { crate::ffi::SetRandomSeed(seed) };
  }

  /// Get a random value between min and max (both included)
  pub fn value(min: i32, max: i32) -> i32 {
    return unsafe { crate::ffi::GetRandomValue(min, max) };
  }

  /// Load random values sequence, no values repeated
  pub fn load_sequence(count: usize, min: i32, max: i32) -> Random {
    let seq = unsafe { crate::ffi::LoadRandomSequence(count as u32, min, max) };

    return Random { sequence: seq };
  }
}

impl Drop for Random {
  /// Unload random values sequence
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadRandomSequence(self.sequence) }
  }
}

impl std::ops::Index<usize> for Random {
  type Output = i32;

  fn index(&self, index: usize) -> &i32 {
    return unsafe { &*self.sequence.add(index) };
  }
}
