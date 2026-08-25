use std::{ffi::CString, os::raw::c_void};

use crate::{shader_uniform_data_type::ShaderUniformDataType, texture::Texture};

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

    let vs_file_name = if vs_file_name.is_empty() {
      0 as *const i8
    } else {
      vs_file_name.as_ptr()
    };

    let fs_file_name = if fs_file_name.is_empty() {
      0 as *const i8
    } else {
      fs_file_name.as_ptr()
    };

    return unsafe { crate::ffi::LoadShader(vs_file_name, fs_file_name) };
  }

  pub fn get_location(&self, uniform_name: &str) -> i32 {
    let uniform_name = CString::new(uniform_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::GetShaderLocation(self.clone(), uniform_name.as_ptr()) };
  }

  pub fn set_value(&self, loc_index: i32, value: &[f32], uniform_type: ShaderUniformDataType) {
    return unsafe {
      crate::ffi::SetShaderValue(
        self.clone(),
        loc_index,
        value.as_ptr() as *const c_void,
        uniform_type,
      )
    };
  }

  pub fn set_value_texture(&self, loc_index: i32, texture: Texture) {
    unsafe {
      crate::ffi::SetShaderValueTexture(self.clone(), loc_index, texture);
    }
  }

  pub fn shader_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginShaderMode(self.clone()) };
    fun();
    unsafe { crate::ffi::EndShaderMode() };
  }
}

impl Drop for Shader {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadShader(self.clone()) };
  }
}
