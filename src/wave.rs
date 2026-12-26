/// Wave, audio wave data
pub struct Wave {
  pub(crate) raw: crate::ffi::Wave,
}

impl Wave {
  /// Load wave data from file
  pub fn load(file_name: &str) -> Wave {
    let file_name =
      std::ffi::CString::new(file_name).expect("[ERROR] `Wave::load`: Expecting a valid path");

    let raw = unsafe { crate::ffi::LoadWave(file_name.as_ptr()) };

    return Wave { raw };
  }

  /// Load wave from memory buffer, fileType refers to extension: i.e. '.wav'
  pub fn load_from_memory(file_type: &str, file_data: &[u8]) -> Wave {
    let file_type = std::ffi::CString::new(file_type)
      .expect("[ERROR] `Wave::load_from_memory`: Expecting a valid file type");

    let raw = unsafe {
      crate::ffi::LoadWaveFromMemory(
        file_type.as_ptr(),
        file_data.as_ptr(),
        file_data.len() as i32,
      )
    };

    return Wave { raw };
  }

  /// Copy a wave to a new wave
  pub fn copy(&self) -> Wave {
    let raw = unsafe { crate::ffi::WaveCopy(self.raw) };

    return Wave { raw };
  }

  /// Load sound from wave data
  pub fn to_sound(&self) -> crate::sound::Sound {
    let raw = unsafe { crate::ffi::LoadSoundFromWave(self.raw) };

    return crate::sound::Sound {
      raw,
      is_alias: false,
    };
  }

  /// Load samples data from wave as a 32bit float data array
  pub fn to_samples(&self) -> Vec<f32> {
    let ptr = unsafe { crate::ffi::LoadWaveSamples(self.raw) };

    if ptr.is_null() {
      return vec![];
    }

    let len = (self.frame_count * self.channels) as usize;
    let samples = unsafe { Vec::from_raw_parts(ptr, len, len) };

    unsafe { crate::ffi::UnloadWaveSamples(ptr) };

    return samples;
  }
}

impl Drop for Wave {
  /// Unload wave data
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadWave(self.raw) };
  }
}

impl std::ops::Deref for Wave {
  type Target = crate::ffi::Wave;

  fn deref(&self) -> &crate::ffi::Wave {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Wave {
  fn deref_mut(&mut self) -> &mut crate::ffi::Wave {
    return &mut self.raw;
  }
}
