use std::ffi::c_void;

#[repr(C)]
pub struct Wave {
  pub frame_count: u32,

  pub sample_rate: u32,

  pub sample_size: u32,

  pub channels: u32,

  data: *mut c_void,
}
