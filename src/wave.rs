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

  pub fn format(&mut self, sample_rate: i32, sample_size: i32, channels: i32) {
    unsafe { crate::ffi::WaveFormat(self, sample_rate, sample_size, channels) };
  }

  pub fn get_data<T>(&self) -> Vec<T> {
    unsafe {
      Vec::from_raw_parts(
        self.data as *mut T,
        self.frame_count as usize,
        self.frame_count as usize,
      )
    }
  }
}
