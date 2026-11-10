#[repr(C)]
#[derive(Clone, Copy)]
/// Music, audio stream, anything longer than ~10 seconds should be streamed
pub struct Music {
  /// Audio stream
  pub(crate) stream: super::AudioStream,

  /// Total number of frames (considering channels)
  pub(crate) frame_count: u32,

  /// Music looping enable
  pub(crate) looping: bool,

  /// Type of music context (audio filetype)
  pub(crate) ctx_type: i32,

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

  pub fn play(&self) {
    unsafe { crate::ffi::PlayMusicStream(*self) }
  }

  pub fn update(&self) {
    unsafe { crate::ffi::UpdateMusicStream(*self) }
  }

  pub fn stop(&self) {
    unsafe { crate::ffi::StopMusicStream(*self) }
  }

  pub fn pause(&self) {
    unsafe { crate::ffi::PauseMusicStream(*self) }
  }

  pub fn resume(&self) {
    unsafe { crate::ffi::ResumeMusicStream(*self) }
  }

  pub fn set_pitch(&self, pitch: f32) {
    unsafe { crate::ffi::SetMusicPitch(*self, pitch) }
  }

  pub fn set_pan(&self, pan: f32) {
    unsafe { crate::ffi::SetMusicPan(*self, pan) }
  }

  pub fn set_volume(&self, volume: f32) {
    unsafe { crate::ffi::SetMusicVolume(*self, volume) }
  }

  pub fn get_time_played(&self) -> f32 {
    unsafe { crate::ffi::GetMusicTimePlayed(*self) }
  }

  pub fn get_time_length(&self) -> f32 {
    unsafe { crate::ffi::GetMusicTimeLength(*self) }
  }
}
