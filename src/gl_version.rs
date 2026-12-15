#[repr(i32)]
/// OpenGL version
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum GlVersion {
  /// Software rendering
  OpenglSoftware = 0,

  /// OpenGL 1.1
  Opengl11,

  /// OpenGL 2.1 (GLSL 120)
  Opengl21,

  /// OpenGL 3.3 (GLSL 330)
  Opengl33,

  /// OpenGL 4.3 (using GLSL 330)
  Opengl43,

  /// OpenGL ES 2.0 (GLSL 100)
  OpenglEs20,

  /// OpenGL ES 3.0 (GLSL 300 es)
  OpenglEs30,
}

impl GlVersion {
  pub fn get() -> GlVersion {
    let version = unsafe { crate::ffi::rlGetVersion() };

    return match version {
      1 => GlVersion::Opengl11,
      2 => GlVersion::Opengl21,
      3 => GlVersion::Opengl33,
      4 => GlVersion::Opengl43,
      5 => GlVersion::OpenglEs20,
      6 => GlVersion::OpenglEs30,
      _ => GlVersion::OpenglSoftware,
    };
  }
}
