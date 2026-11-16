#[repr(i32)]
/// Mouse cursor
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum MouseCursor {
  /// Default pointer shape
  Default = 0,

  /// Arrow shape
  Arrow = 1,

  /// Text writing cursor shape
  IBeam = 2,

  /// Cross shape
  Crosshair = 3,

  /// Pointing hand cursor
  PointingHand = 4,

  /// Horizontal resize/move arrow shape
  ResizeEw = 5,

  /// Vertical resize/move arrow shape
  ResizeNs = 6,

  /// Top-left to bottom-right diagonal resize/move arrow shape
  ResizeNwse = 7,

  /// The top-right to bottom-left diagonal resize/move arrow shape
  ResizeNesw = 8,

  /// The omnidirectional resize/move cursor shape
  ResizeAll = 9,

  /// The operation-not-allowed shape
  NotAllowed = 10,
}
