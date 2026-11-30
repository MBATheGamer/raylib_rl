/// Sound struct
#[derive(Clone)]
pub struct Sound {
  pub(crate) raw: crate::ffi::Sound,
  pub(crate) is_alias: bool,
}

impl Sound {
  /// Load sound from file
  pub fn load(file_name: &str) -> Sound {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid file name");
    let raw = unsafe { crate::ffi::LoadSound(file_name.as_ptr()) };

    return Sound {
      raw,
      is_alias: false,
    };
  }

  /// Load sound alias, new sound that shares the same sample data as the source sound, does not own the sound data
  pub fn load_alias(&self) -> Sound {
    let raw = unsafe { crate::ffi::LoadSoundAlias(self.raw) };

    return Sound {
      raw,
      is_alias: true,
    };
  }
}

impl Drop for Sound {
  // Unload sound
  fn drop(&mut self) {
    if self.is_alias {
      unsafe { crate::ffi::UnloadSoundAlias(self.raw) };
    } else {
      unsafe { crate::ffi::UnloadSound(self.raw) }
    }
  }
}

impl std::ops::Deref for Sound {
  type Target = crate::ffi::Sound;

  fn deref(&self) -> &crate::ffi::Sound {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Sound {
  fn deref_mut(&mut self) -> &mut crate::ffi::Sound {
    return &mut self.raw;
  }
}
