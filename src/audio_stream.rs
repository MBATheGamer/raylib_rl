use std::ffi::c_void;

#[repr(C)]
struct AudioBuffer {
  _private: [u8; 0],
}

#[repr(C)]
struct AudioProcessor {
  _private: [u8; 0],
}

#[repr(C)]
#[derive(Clone)]
pub struct AudioStream {
  buffer: *mut AudioBuffer,
  processor: *mut AudioProcessor,

  sample_rate: u32,
  sample_size: u32,
  channels: u32,
}

impl AudioStream {
  pub fn set_buffer_default_size(size: i32) {
    unsafe { crate::ffi::SetAudioStreamBufferSizeDefault(size) }
  }

  pub fn load(sample_rate: u32, sample_size: u32, channels: u32) -> AudioStream {
    unsafe { crate::ffi::LoadAudioStream(sample_rate, sample_size, channels) }
  }

  pub fn is_processed(&self) -> bool {
    unsafe { crate::ffi::IsAudioStreamProcessed(self.clone()) }
  }

  pub fn play(&self) {
    unsafe { crate::ffi::PlayAudioStream(self.clone()) }
  }

  pub fn update<T>(&self, data: &[T], frame_count: i32) {
    unsafe {
      crate::ffi::UpdateAudioStream(self.clone(), data.as_ptr() as *const c_void, frame_count)
    }
  }

  pub fn set_pan(&self, pan: f32) {
    unsafe { crate::ffi::SetAudioStreamPan(self.clone(), pan) }
  }
}

impl Drop for AudioStream {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadAudioStream(self.clone()) }
  }
}
