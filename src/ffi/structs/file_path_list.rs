#[repr(C)]
/// File path list
#[derive(Clone, Copy)]
pub struct FilePathList {
  /// Filepaths entries count
  pub(crate) count: std::ffi::c_uint,

  /// Filepaths entries
  pub(crate) paths: *mut *mut std::ffi::c_char,
}

impl FilePathList {
  pub fn get_paths(&self) -> Vec<String> {
    let mut out = Vec::with_capacity(self.count as usize);

    for i in 0..self.count as usize {
      let c_ptr = unsafe { *self.paths.add(i) };

      if !c_ptr.is_null() {
        let s = unsafe {
          std::ffi::CStr::from_ptr(c_ptr)
            .to_str()
            .expect("[ERROR] Expecting a valid path")
        };
        out.push(s.to_string());
      }
    }

    return out;
  }
}

impl std::ops::Index<usize> for FilePathList {
  type Output = str;

  fn index(&self, index: usize) -> &str {
    let c_ptr = unsafe { *self.paths.add(index) };

    unsafe {
      std::ffi::CStr::from_ptr(c_ptr)
        .to_str()
        .expect("[ERROR] Expecting a valid path")
    }
  }
}
