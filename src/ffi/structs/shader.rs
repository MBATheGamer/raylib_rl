#[repr(C)]
/// Shader
#[derive(Clone, Copy)]
pub struct Shader {
  /// Shader program id
  pub(crate) id: u32,

  /// Shader locations array (RL_MAX_SHADER_LOCATIONS)
  pub(crate) locs: *mut i32,
}

impl Shader {
  /// Get shader uniform location
  pub fn get_location(&self, uniform_name: &str) -> i32 {
    let uniform_name =
      std::ffi::CString::new(uniform_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::GetShaderLocation(*self, uniform_name.as_ptr()) };
  }

  /// Set shader uniform value
  pub fn set_value(
    &self,
    loc_index: i32,
    value: &[f32],
    uniform_type: crate::prelude::ShaderUniformDataType,
  ) {
    unsafe {
      crate::ffi::SetShaderValue(
        *self,
        loc_index,
        value.as_ptr() as *const std::ffi::c_void,
        uniform_type,
      )
    };
  }

  /// Set shader uniform value and bind the texture (sampler2d)
  pub fn set_value_texture(&self, loc_index: i32, texture: &crate::prelude::Texture) {
    unsafe { crate::ffi::SetShaderValueTexture(*self, loc_index, texture.raw) }
  }

  /// Custom shader drawing
  pub fn shader_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginShaderMode(*self) };
    fun();
    unsafe { crate::ffi::EndShaderMode() };
  }
}
