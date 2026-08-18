use std::ffi::c_void;

use crate::audio_stream::AudioStream;

#[repr(C)]
pub struct Music {
  stream: AudioStream,
  frame_count: u32,
  looping: bool,
  ctx_type: i32,
  ctx_data: *mut c_void,
}
