/// File-related functions container
pub struct File;

impl File {
  /// Load file data as byte array (read)
  pub fn load_data(file_name: &str) -> Vec<u8> {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let mut data_size = 0;
    let ptr = unsafe { crate::ffi::LoadFileData(file_name.as_ptr(), &mut data_size) };

    if ptr.is_null() {
      return vec![];
    }

    let data_size = data_size as usize;
    let data = unsafe { Vec::from_raw_parts(ptr as *mut u8, data_size, data_size) };

    unsafe { crate::ffi::UnloadFileData(ptr) };

    return data;
  }

  /// Save data to file from byte array (write), returns true on success
  pub fn save_data<T>(file_name: &str, data: &[T]) -> bool {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return unsafe {
      crate::ffi::SaveFileData(
        file_name.as_ptr(),
        data.as_ptr() as *const std::ffi::c_void,
        data.len() as i32,
      )
    };
  }

  /// Load text data from file (read), returns a '\0' terminated string
  pub fn load_text(file_name: &str) -> &'static str {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let ptr = unsafe { crate::ffi::LoadFileText(file_name.as_ptr()) };

    if ptr.is_null() {
      return "";
    } else {
      return unsafe {
        std::ffi::CStr::from_ptr(ptr)
          .to_str()
          .expect("[ERROR] Expecting a valid string")
      };
    }
  }

  /// Save text data to file (write), string must be '\0' terminated, returns true on success
  pub fn save_text(file_name: &str, text: &str) -> bool {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let text = std::ffi::CString::new(text).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::SaveFileText(file_name.as_ptr(), text.as_ptr()) };
  }
}
