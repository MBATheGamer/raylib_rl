#[repr(u32)]
/// System/Window config flags
#[derive(Clone, Copy, PartialEq, PartialOrd)]
/// NOTE: Every bit registers one state (use it with bit masks)
/// By default all flags are set to 0
pub enum ConfigFlags {
  /// Set to try enabling V-Sync on GPU
  VsyncHint = 0x00000040,

  /// Set to run program in fullscreen
  FullscreenMode = 0x00000002,

  /// Set to allow resizable window
  WindowResizable = 0x00000004,

  /// Set to disable window decoration (frame and buttons)
  WindowUndecorated = 0x00000008,

  /// Set to hide window
  WindowHidden = 0x00000080,

  /// Set to minimize window (iconify)
  WindowMinimized = 0x00000200,

  /// Set to maximize window (expanded to monitor)
  WindowMaximized = 0x00000400,

  /// Set to window non focused
  WindowUnfocused = 0x00000800,

  /// Set to window always on top
  WindowTopmost = 0x00001000,

  /// Set to allow windows running while minimized
  WindowAlwaysRun = 0x00000100,

  /// Set to allow transparent framebuffer
  WindowTransparent = 0x00000010,

  /// Set to support HighDPI
  WindowHighDPI = 0x00002000,

  /// Set to support mouse passthrough, only supported when ConfigFlags::WindowUndecorated
  WindowMousePassthrough = 0x00004000,

  /// Set to run program in borderless windowed mode
  BorderlessWindowedMode = 0x00008000,

  /// Set to try enabling MSAA 4X
  MSAA4xHint = 0x00000020,

  /// Set to try enabling interlaced video format (for V3D)
  InterlacedHint = 0x00010000,
}

impl std::ops::BitOr for ConfigFlags {
  type Output = u32;

  fn bitor(self, rhs: ConfigFlags) -> u32 {
    self as u32 | rhs as u32
  }
}

impl std::ops::BitOr<u32> for ConfigFlags {
  type Output = u32;

  fn bitor(self, rhs: u32) -> u32 {
    self as u32 | rhs
  }
}
