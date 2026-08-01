use std::ffi::CString;

#[repr(C)]
#[derive(Clone)]
pub struct Shader {
  pub id: u32,
  pub locs: *mut i32,
}

impl Shader {
  pub fn load(vs_file_name: &str, fs_file_name: &str) -> Shader {
    let vs_file_name = CString::new(vs_file_name).expect("[ERROR] Expecting a valid string");
    let fs_file_name = CString::new(fs_file_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::LoadShader(vs_file_name.as_ptr(), fs_file_name.as_ptr()) };
  }

  pub fn get_location(&self, uniform_name: &str) -> i32 {
    let uniform_name = CString::new(uniform_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::GetShaderLocation(self.clone(), uniform_name.as_ptr()) };
  }
}
