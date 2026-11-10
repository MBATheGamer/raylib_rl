use std::ops::{Deref, DerefMut};

pub struct AudioStream {
  pub(crate) raw: crate::ffi::AudioStream,
}

impl AudioStream {
  pub fn set_buffer_default_size(size: i32) {
    unsafe { crate::ffi::SetAudioStreamBufferSizeDefault(size) }
  }

  pub fn load(sample_rate: u32, sample_size: u32, channels: u32) -> AudioStream {
    let raw = unsafe { crate::ffi::LoadAudioStream(sample_rate, sample_size, channels) };

    return AudioStream { raw };
  }
}

impl Drop for AudioStream {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadAudioStream(self.raw) };
  }
}

impl Deref for AudioStream {
  type Target = crate::ffi::AudioStream;

  fn deref(&self) -> &crate::ffi::AudioStream {
    return &self.raw;
  }
}

impl DerefMut for AudioStream {
  fn deref_mut(&mut self) -> &mut crate::ffi::AudioStream {
    return &mut self.raw;
  }
}
