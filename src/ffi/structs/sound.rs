#[repr(C)]
/// Sound
#[derive(Clone, Copy)]
pub struct Sound {
  /// Audio stream
  pub(crate) stream: super::AudioStream,

  /// Total number of frames (considering channels)
  pub(crate) frame_count: u32,
}

impl Sound {
  pub fn is_playing(&self) -> bool {
    unsafe { crate::ffi::IsSoundPlaying(*self) }
  }

  pub fn play(&self) {
    unsafe { crate::ffi::PlaySound(*self) }
  }

  pub fn set_volume(&self, volume: f32) {
    unsafe { crate::ffi::SetSoundVolume(*self, volume) }
  }

  pub fn set_pan(&self, pan: f32) {
    unsafe { crate::ffi::SetSoundPan(*self, pan) }
  }
}
