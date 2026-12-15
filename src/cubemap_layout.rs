#[repr(i32)]
/// Cubemap layouts
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum CubemapLayout {
  /// Automatically detect layout type
  AutoDetect = 0,

  /// Layout is defined by a vertical line with faces
  LineVertical,

  /// Layout is defined by a horizontal line with faces
  LineHorizontal,

  /// Layout is defined by a 3x4 cross with cubemap faces
  CrossThreeByFour,

  /// Layout is defined by a 4x3 cross with cubemap faces
  CrossFourByThree,
}
