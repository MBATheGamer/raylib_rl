use std::ffi::{c_void, CString};

use crate::audio_stream::AudioStream;

#[repr(C)]
pub struct Music {
  stream: AudioStream,
  frame_count: u32,
  pub looping: bool,
  ctx_type: i32,
  ctx_data: *mut c_void,
}

impl Music {
  pub fn load(file_name: &str) -> Music {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid path");

    unsafe { crate::ffi::LoadMusicStream(file_name.as_ptr()) }
  }
}
