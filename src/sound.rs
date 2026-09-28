use std::{ffi::CString, mem::ManuallyDrop};

use crate::audio_stream::AudioStream;

#[repr(C)]
#[derive(Clone)]
pub struct SoundRaw {
  stream: ManuallyDrop<AudioStream>,
  frame_count: u32,
}

#[derive(Clone)]
pub struct Sound {
  sound: SoundRaw,
  is_alias: bool,
}

impl Sound {
  pub fn load(file_name: &str) -> Sound {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid file name");
    Sound {
      sound: unsafe { crate::ffi::LoadSound(file_name.as_ptr()) },
      is_alias: false,
    }
  }

  pub fn load_alias(&self) -> Sound {
    Sound {
      sound: unsafe { crate::ffi::LoadSoundAlias(self.sound.clone()) },
      is_alias: true,
    }
  }

  pub fn is_playing(&self) -> bool {
    unsafe { crate::ffi::IsSoundPlaying(self.sound.clone()) }
  }

  pub fn play(&self) {
    unsafe { crate::ffi::PlaySound(self.sound.clone()) }
  }

  pub fn set_volume(&self, volume: f32) {
    unsafe { crate::ffi::SetSoundVolume(self.sound.clone(), volume) }
  }

  pub fn set_pan(&self, pan: f32) {
    unsafe { crate::ffi::SetSoundPan(self.sound.clone(), pan) }
  }
}

impl Drop for Sound {
  fn drop(&mut self) {
    if self.is_alias {
      unsafe { crate::ffi::UnloadSoundAlias(self.sound.clone()) };
    } else {
      unsafe { crate::ffi::UnloadSound(self.sound.clone()) }
    }
  }
}
