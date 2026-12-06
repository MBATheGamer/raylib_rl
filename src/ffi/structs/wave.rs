#[repr(C)]
#[derive(Clone, Copy)]
/// Wave, audio wave data
pub struct Wave {
  /// Total number of frames (considering channels)
  pub(crate) frame_count: std::ffi::c_uint,

  /// Frequency (samples per second)
  pub(crate) sample_rate: std::ffi::c_uint,

  /// Bit depth (bits per sample): 8, 16, 32 (24 not supported)
  pub(crate) sample_size: std::ffi::c_uint,

  /// Number of channels (1-mono, 2-stereo, ...)
  pub(crate) channels: std::ffi::c_uint,

  /// Buffer data pointer
  pub(crate) data: *mut std::ffi::c_void,
}

impl Wave {
  pub fn frame_count(&self) -> u32 {
    return self.frame_count;
  }

  pub fn sample_rate(&self) -> u32 {
    return self.sample_rate;
  }

  pub fn sample_size(&self) -> u32 {
    return self.sample_size;
  }

  pub fn channels(&self) -> u32 {
    return self.channels;
  }

  pub fn data<T>(&self) -> Vec<T> {
    return unsafe {
      Vec::from_raw_parts(
        self.data as *mut T,
        (self.frame_count * self.channels) as usize,
        (self.frame_count * self.channels) as usize,
      )
    };
  }

  /// Check if wave data is valid (data loaded and parameters)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsWaveValid(*self) };
  }

  /// Load sound from wave data
  pub fn to_sound(self) -> crate::sound::Sound {
    let raw = unsafe { crate::ffi::LoadSoundFromWave(self) };

    return crate::sound::Sound {
      raw,
      is_alias: false,
    };
  }

  /// Export wave data to file, returns true on success
  pub fn export(&self, file_name: &str) -> bool {
    let file_name = std::ffi::CString::new(file_name)
      .expect("[ERROR] `Wave::export`: Expecting a valid file name");

    return unsafe { crate::ffi::ExportWave(*self, file_name.as_ptr()) };
  }

  /// Crop a wave to defined frames range
  pub fn crop(&mut self, init_frame: i32, final_frame: i32) {
    unsafe { crate::ffi::WaveCrop(self, init_frame, final_frame) };
  }

  /// Convert wave data to desired format
  pub fn format(&mut self, sample_rate: i32, sample_size: i32, channels: i32) {
    unsafe { crate::ffi::WaveFormat(self, sample_rate, sample_size, channels) };
  }

  /// Load samples data from wave as a 32bit float data array
  pub fn to_samples(self) -> Vec<f32> {
    let ptr = unsafe { crate::ffi::LoadWaveSamples(self) };

    return unsafe {
      Vec::from_raw_parts(
        ptr,
        (self.frame_count * self.channels) as usize,
        (self.frame_count * self.channels) as usize,
      )
    };
  }
}
