#[repr(i32)]
/// Camera system modes
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum CameraMode {
  /// Camera custom, controlled by user (UpdateCamera() does nothing)
  Custom = 0,

  /// Camera free mode
  Free,

  /// Camera orbital, around target, zoom supported
  Orbital,

  /// Camera first person
  FirstPerson,

  /// Camera third person
  ThirdPerson,
}
