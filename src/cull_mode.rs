#[repr(i32)]
/// Face culling mode
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum CullMode {
  /// Front face
  FaceFront = 0,

  /// Back face
  FaceBack,
}
