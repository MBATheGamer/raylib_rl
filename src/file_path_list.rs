/// File path list
pub struct FilePathList {
  pub(crate) raw: crate::ffi::FilePathList,
}

impl Drop for FilePathList {
  /// Unload dropped filepaths
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadDroppedFiles(self.raw) }
  }
}

impl std::ops::Deref for FilePathList {
  type Target = crate::ffi::FilePathList;

  fn deref(&self) -> &crate::ffi::FilePathList {
    return &self.raw;
  }
}

impl std::ops::DerefMut for FilePathList {
  fn deref_mut(&mut self) -> &mut crate::ffi::FilePathList {
    return &mut self.raw;
  }
}
