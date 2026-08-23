use std::{ffi::CString, mem::ManuallyDrop};

use crate::audio_stream::AudioStream;

#[repr(C)]
#[derive(Clone)]
pub struct Sound {
  stream: ManuallyDrop<AudioStream>,
  frame_count: u32,
}

impl Sound {
  pub fn load(file_name: &str) -> Sound {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid file name");
    unsafe { crate::ffi::LoadSound(file_name.as_ptr()) }
  }

  pub fn load_alias(&self) -> Sound {
    unsafe { crate::ffi::LoadSoundAlias(self.clone()) }
  }

  pub fn play(&self) {
    unsafe { crate::ffi::PlaySound(self.clone()) }
  }
}

impl Drop for Sound {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadSound(self.clone()) }
  }
}
