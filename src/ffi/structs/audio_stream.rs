#[repr(C)]
// Opaque structs declaration
// NOTE: Actual struct is defined internally in raudio module
struct AudioBuffer {
  _private: [u8; 0],
}

#[repr(C)]
// Opaque structs declaration
// NOTE: Actual struct is defined internally in raudio module
struct AudioProcessor {
  _private: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
/// AudioStream, custom audio stream
pub struct AudioStream {
  /// Pointer to internal data used by the audio system
  buffer: *mut AudioBuffer,

  /// Pointer to internal data processor, useful for audio effects
  processor: *mut AudioProcessor,

  /// Frequency (samples per second)
  pub(crate) sample_rate: std::ffi::c_uint,

  /// Bit depth (bits per sample): 8, 16, 32 (24 not supported)
  pub(crate) sample_size: std::ffi::c_uint,

  /// Number of channels (1-mono, 2-stereo, ...)
  pub(crate) channels: std::ffi::c_uint,
}

impl AudioStream {
  /// Check if an audio stream is valid (buffers initialized)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsAudioStreamValid(*self) };
  }

  /// Update audio stream buffers with data
  pub fn update<T>(&self, data: &[T], frame_count: i32) {
    unsafe { crate::ffi::UpdateAudioStream(*self, data.as_ptr().cast(), frame_count) };
  }

  /// Check if any audio stream buffers requires refill
  pub fn is_processed(&self) -> bool {
    return unsafe { crate::ffi::IsAudioStreamProcessed(*self) };
  }

  /// Play audio stream
  pub fn play(&self) {
    unsafe { crate::ffi::PlayAudioStream(*self) };
  }

  /// Pause audio stream
  pub fn pause(&self) {
    unsafe { crate::ffi::PauseAudioStream(*self) };
  }

  /// Resume audio stream
  pub fn resume(&self) {
    unsafe { crate::ffi::ResumeAudioStream(*self) };
  }

  /// Check if audio stream is playing
  pub fn is_playing(&self) -> bool {
    return unsafe { crate::ffi::IsAudioStreamPlaying(*self) };
  }

  /// Stop audio stream
  pub fn stop(&self) {
    unsafe { crate::ffi::StopAudioStream(*self) };
  }

  // Set volume for audio stream (1.0 is max level)
  pub fn set_volume(&self, volume: f32) {
    unsafe { crate::ffi::SetAudioStreamVolume(*self, volume) };
  }

  // Set pitch for audio stream (1.0 is base level)
  pub fn set_pitch(&self, pitch: f32) {
    unsafe { crate::ffi::SetAudioStreamPitch(*self, pitch) };
  }

  /// Set pan for audio stream (-1.0 left, 0.0 center, 1.0 right)
  pub fn set_pan(&self, pan: f32) {
    unsafe { crate::ffi::SetAudioStreamPan(*self, pan) };
  }
}
