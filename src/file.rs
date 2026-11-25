use std::ffi::CString;

pub struct File;

impl File {
  /// Load file data as byte array (read)
  pub fn load_data(file_name: &str) -> Vec<u8> {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let mut data_size = 0;
    let ptr = unsafe { crate::ffi::LoadFileData(file_name.as_ptr(), &mut data_size) };

    unsafe { Vec::from_raw_parts(ptr as *mut u8, data_size as usize, data_size as usize) }
  }

  /// Save data to file from byte array (write), returns true on success
  pub fn save_data<T>(file_name: &str, data: &[T]) -> bool {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return unsafe {
      crate::ffi::SaveFileData(
        file_name.as_ptr(),
        data.as_ptr() as *const std::ffi::c_void,
        data.len() as i32,
      )
    };
  }
}
