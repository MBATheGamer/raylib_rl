pub struct AudioDevice;

impl AudioDevice {
  /// Initialize audio device and context
  pub fn new() -> AudioDevice {
    unsafe { crate::ffi::InitAudioDevice() };

    return AudioDevice;
  }

  /// Check if audio device has been initialized successfully
  pub fn is_ready(&self) -> bool {
    return unsafe { crate::ffi::IsAudioDeviceReady() };
  }

  /// Set master volume (listener)
  pub fn set_master_volume(&self, volume: f32) {
    unsafe { crate::ffi::SetMasterVolume(volume) };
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
