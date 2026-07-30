#[repr(C)]
pub struct FilePathList {
  pub capacity: u32,
  pub count: u32,
  paths: *mut *mut i8,
}
