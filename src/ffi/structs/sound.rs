#[repr(C)]
/// Sound struct
#[derive(Clone, Copy)]
pub struct Sound {
  /// Audio stream
  pub(crate) stream: super::AudioStream,

  /// Total number of frames (considering channels)
  pub(crate) frame_count: std::ffi::c_uint,
}

impl Sound {
  // Check if sound is valid (data loaded and buffers initialized)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsSoundValid(*self) };
  }

  /// Update sound buffer with new data (default data format: 32 bit float, stereo)
  pub fn update(&self, data: &[f32]) {
    unsafe {
      crate::ffi::UpdateSound(
        *self,
        data.as_ptr().cast(),
        (data.len() / self.stream.channels as usize) as i32,
      )
    };
  }

  /// Play a sound
  pub fn play(&self) {
    unsafe { crate::ffi::PlaySound(*self) };
  }

  /// Stop playing a sound
  pub fn stop(&self) {
    unsafe { crate::ffi::StopSound(*self) };
  }

  /// Pause a sound
  pub fn pause(&self) {
    unsafe { crate::ffi::PauseSound(*self) };
  }

  /// Resume a paused sound
  pub fn resume(&self) {
    unsafe { crate::ffi::ResumeSound(*self) };
  }

  /// Check if sound is currently playing
  pub fn is_playing(&self) -> bool {
    return unsafe { crate::ffi::IsSoundPlaying(*self) };
  }

  /// Set volume for a sound (1.0 is max level)
  pub fn set_volume(&self, volume: f32) {
    unsafe { crate::ffi::SetSoundVolume(*self, volume) };
  }

  /// Set pitch for a sound (1.0 is base level)
  pub fn set_pitch(&self, pitch: f32) {
    unsafe { crate::ffi::SetSoundPitch(*self, pitch) };
  }

  /// Set pan for a sound (-1.0 left, 0.0 center, 1.0 right)
  pub fn set_pan(&self, pan: f32) {
    unsafe { crate::ffi::SetSoundPan(*self, pan) };
  }
}
