#[repr(C)]
#[derive(Clone, Copy)]
/// Music, audio stream, anything longer than ~10 seconds should be streamed
pub struct Music {
  /// Audio stream
  pub(crate) stream: super::AudioStream,

  /// Total number of frames (considering channels)
  pub(crate) frame_count: std::ffi::c_uint,

  /// Music looping enable
  pub(crate) looping: bool,

  /// Type of music context (audio filetype)
  pub(crate) ctx_type: std::ffi::c_int,

  /// Audio context data, depends on type
  pub(crate) ctx_data: *mut std::ffi::c_void,
}

impl Music {
  pub fn enable_loop(&mut self) {
    self.looping = true;
  }

  pub fn disable_loop(&mut self) {
    self.looping = false;
  }

  /// Check if music stream is valid (context and buffers initialized)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsMusicValid(*self) };
  }

  /// Start music playing
  pub fn play(&self) {
    unsafe { crate::ffi::PlayMusicStream(*self) };
  }

  /// Check if music is playing
  pub fn is_playing(&self) -> bool {
    return unsafe { crate::ffi::IsMusicStreamPlaying(*self) };
  }

  /// Update buffers for music streaming
  pub fn update(&self) {
    unsafe { crate::ffi::UpdateMusicStream(*self) };
  }

  /// Stop music playing
  pub fn stop(&self) {
    unsafe { crate::ffi::StopMusicStream(*self) };
  }

  /// Pause music playing
  pub fn pause(&self) {
    unsafe { crate::ffi::PauseMusicStream(*self) };
  }

  /// Resume playing paused music
  pub fn resume(&self) {
    unsafe { crate::ffi::ResumeMusicStream(*self) };
  }

  /// Seek music to a position (in seconds)
  pub fn seek(&self, position: f32) {
    unsafe { crate::ffi::SeekMusicStream(*self, position) };
  }

  /// Set volume for music (1.0 is max level)
  pub fn set_volume(&self, volume: f32) {
    unsafe { crate::ffi::SetMusicVolume(*self, volume) };
  }

  /// Set pitch for music (1.0 is base level)
  pub fn set_pitch(&self, pitch: f32) {
    unsafe { crate::ffi::SetMusicPitch(*self, pitch) };
  }

  /// Set pan for music (-1.0 left, 0.0 center, 1.0 right)
  pub fn set_pan(&self, pan: f32) {
    unsafe { crate::ffi::SetMusicPan(*self, pan) };
  }

  /// Get music time length (in seconds)
  pub fn time_played(&self) -> f32 {
    return unsafe { crate::ffi::GetMusicTimePlayed(*self) };
  }

  /// Get current music time played (in seconds)
  pub fn time_length(&self) -> f32 {
    return unsafe { crate::ffi::GetMusicTimeLength(*self) };
  }
}
