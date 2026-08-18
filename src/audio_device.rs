pub struct AudioDevice;

impl AudioDevice {
  pub fn new() -> Self {
    unsafe { crate::ffi::InitAudioDevice() }
    Self
  }
}

impl Drop for AudioDevice {
  fn drop(&mut self) {
    unsafe { crate::ffi::CloseAudioDevice() }
  }
}
