pub struct AudioDevice;

impl AudioDevice {
  pub fn new() -> Self {
    unsafe { crate::ffi::InitAudioDevice() }
    Self
  }
}
