pub struct AudioDevice;

impl AudioDevice {
  /// Initialize audio device and context
  pub fn new() -> AudioDevice {
    unsafe { crate::ffi::InitAudioDevice() };

    return AudioDevice;
  }
}

impl Default for AudioDevice {
  /// Initialize audio device and context
  fn default() -> AudioDevice {
    unsafe { crate::ffi::InitAudioDevice() };

    return AudioDevice;
  }
}

impl Drop for AudioDevice {
  /// Close the audio device and context
  fn drop(&mut self) {
    unsafe { crate::ffi::CloseAudioDevice() };
  }
}
