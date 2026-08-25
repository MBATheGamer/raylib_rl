use std::ffi::{c_void, CString};

#[repr(C)]
pub struct Wave {
  pub frame_count: u32,

  pub sample_rate: u32,

  pub sample_size: u32,

  pub channels: u32,

  data: *mut c_void,
}

impl Wave {
  pub fn load(file_name: &str) -> Wave {
    let file_name = CString::new(file_name).expect("[ERROR] `Wave::load`: Expecting a valid path");

    return unsafe { crate::ffi::LoadWave(file_name.as_ptr()) };
  }
}
