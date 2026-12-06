#[repr(C)]
/// Shader
#[derive(Clone, Copy)]
pub struct Shader {
  /// Shader program id
  pub(crate) id: std::ffi::c_uint,

  /// Shader locations array (RL_MAX_SHADER_LOCATIONS)
  pub(crate) locs: *mut std::ffi::c_int,
}

impl Shader {
  /// Check if shader is valid (loaded on GPU)
  pub fn is_valid(&self) -> bool {
    return self.id > 0 && !self.locs.is_null();
  }

  /// Get shader uniform location
  pub fn location(&self, uniform_name: &str) -> i32 {
    let uniform_name =
      std::ffi::CString::new(uniform_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::rlGetLocationUniform(self.id, uniform_name.as_ptr()) };
  }

  /// Get shader attribute location
  pub fn location_attrib(&self, attrib_name: &str) -> i32 {
    let attrib_name =
      std::ffi::CString::new(attrib_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::rlGetLocationAttrib(self.id, attrib_name.as_ptr()) };
  }

  /// Set shader uniform value
  pub fn set_value(
    &self,
    loc_index: i32,
    value: &[f32],
    uniform_type: crate::prelude::ShaderUniformDataType,
  ) {
    if loc_index > -1 {
      unsafe { crate::ffi::rlEnableShader(self.id) };
      unsafe {
        crate::ffi::rlSetUniform(
          loc_index,
          value.as_ptr() as *const std::ffi::c_void,
          uniform_type as i32,
          1,
        )
      };
    }
  }

  /// Set shader uniform value vector
  pub fn set_values(
    &self,
    loc_index: i32,
    value: &[f32],
    uniform_type: crate::prelude::ShaderUniformDataType,
  ) {
    if loc_index > -1 {
      unsafe { crate::ffi::rlEnableShader(self.id) };
      unsafe {
        crate::ffi::rlSetUniform(
          loc_index,
          value.as_ptr() as *const std::ffi::c_void,
          uniform_type as i32,
          value.len() as i32,
        )
      };
    }
  }

  /// Set shader uniform value (matrix 4x4)
  pub fn set_value_matrix(&self, loc_index: i32, mat: crate::prelude::Matrix) {
    if loc_index > -1 {
      unsafe { crate::ffi::rlEnableShader(self.id) };
      unsafe { crate::ffi::rlSetUniformMatrix(loc_index, mat) };
    }
  }

  /// Set shader uniform value and bind the texture (sampler2d)
  pub fn set_value_texture(&self, loc_index: i32, texture: &crate::prelude::Texture) {
    if loc_index > -1 {
      unsafe { crate::ffi::rlEnableShader(self.id) };
      unsafe { crate::ffi::rlSetUniformSampler(loc_index, texture.raw.id) };
    }
  }

  /// Custom shader drawing
  pub fn shader_mode<Fn: FnOnce()>(&self, fun: Fn) {
    // BeginShaderMode(self)
    unsafe { crate::ffi::rlSetShader(self.id, self.locs) };
    fun();
    // EndShaderMode()
    unsafe {
      crate::ffi::rlSetShader(
        crate::ffi::rlGetShaderIdDefault(),
        crate::ffi::rlGetShaderLocsDefault(),
      );
    }
  }
}
