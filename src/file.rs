use std::ffi::CString;

pub struct File;

impl File {
  pub fn load_data(file_name: &str) -> Vec<u8> {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let mut data_size = 0;
    let ptr = unsafe { crate::ffi::LoadFileData(file_name.as_ptr(), &mut data_size) };

    unsafe { Vec::from_raw_parts(ptr as *mut u8, data_size as usize, data_size as usize) }
  }
}
