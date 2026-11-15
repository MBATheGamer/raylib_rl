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
  pub(crate) sample_rate: u32,

  /// Bit depth (bits per sample): 8, 16, 32 (24 not supported)
  pub(crate) sample_size: u32,

  /// Number of channels (1-mono, 2-stereo, ...)
  pub(crate) channels: u32,
}

impl AudioStream {
  pub fn is_processed(&self) -> bool {
    return unsafe { crate::ffi::IsAudioStreamProcessed(*self) };
  }

  pub fn play(&self) {
    unsafe { crate::ffi::PlayAudioStream(*self) };
  }

  pub fn update<T>(&self, data: &[T], frame_count: i32) {
    unsafe {
      crate::ffi::UpdateAudioStream(*self, data.as_ptr() as *const std::ffi::c_void, frame_count)
    };
  }

  pub fn set_pan(&self, pan: f32) {
    unsafe { crate::ffi::SetAudioStreamPan(*self, pan) };
  }
}
