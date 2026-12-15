#[repr(i32)]
/// N-patch layout
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum NPatchLayout {
  /// Npatch layout: 3x3 tiles
  NinePatch = 0,

  /// Npatch layout: 1x3 tiles
  ThreePatchVertical,

  /// Npatch layout: 3x1 tiles
  ThreePatchHorizontal,
}
