use std::ffi::CString;

pub trait FileExtension {
  fn is_file_extension(&self, ext: &str) -> bool;
}

impl FileExtension for str {
  fn is_file_extension(&self, ext: &str) -> bool {
    let file_name = CString::new(self).expect("[ERROR] Expecting a valid string");
    let ext = CString::new(ext).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::IsFileExtension(file_name.as_ptr(), ext.as_ptr()) }
  }
}
