use std::{ffi::CStr, ops::Index};

#[repr(C)]
#[derive(Clone)]
pub struct FilePathList {
  pub capacity: u32,
  pub count: u32,
  paths: *mut *mut i8,
}

impl FilePathList {
  pub fn get_paths(&self) -> Vec<String> {
    let mut out = Vec::with_capacity(self.count as usize);

    for i in 0..self.count as usize {
      let c_ptr = unsafe { *self.paths.add(i) };

      if !c_ptr.is_null() {
        let s = unsafe {
          CStr::from_ptr(c_ptr)
            .to_str()
            .expect("[ERROR] Expecting a valid path")
        };
        out.push(s.to_string());
      }
    }

    return out;
  }
}

impl Index<usize> for FilePathList {
  type Output = str;

  fn index(&self, index: usize) -> &str {
    let c_ptr = unsafe { *self.paths.add(index) };

    unsafe {
      CStr::from_ptr(c_ptr)
        .to_str()
        .expect("[ERROR] Expecting a valid path")
    }
  }
}

impl Drop for FilePathList {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadDroppedFiles(self.clone()) }
  }
}
