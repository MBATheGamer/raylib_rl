pub struct AudioDevice;

impl AudioDevice {
  pub fn new() -> AudioDevice {
    unsafe { crate::ffi::InitAudioDevice() }
    AudioDevice
  }
}

impl Default for AudioDevice {
  fn default() -> AudioDevice {
    unsafe { crate::ffi::InitAudioDevice() }
    AudioDevice
  }
}

impl Drop for AudioDevice {
  fn drop(&mut self) {
    unsafe { crate::ffi::CloseAudioDevice() }
  }
}
