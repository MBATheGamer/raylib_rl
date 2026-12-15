#[repr(u32)]
/// Automation events type
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum AutomationEventType {
  EventNone = 0,

  // Input events
  /// param[0]: key
  InputKeyUp,

  /// param[0]: key
  InputKeyDown,

  /// param[0]: key
  InputKeyPressed,

  /// param[0]: key
  InputKeyReleased,

  /// param[0]: button
  InputMouseButtonUp,

  /// param[0]: button
  InputMouseButtonDown,

  /// param[0]: x, param[1]: y
  InputMousePosition,

  /// param[0]: x delta, param[1]: y delta
  InputMouseWheelMotion,

  /// param[0]: gamepad
  InputGamepadConnect,

  /// param[0]: gamepad
  InputGamepadDisconnect,

  /// param[0]: button
  InputGamepadButtonUp,

  /// param[0]: button
  InputGamepadButtonDown,

  /// param[0]: axis, param[1]: delta
  InputGamepadAxisMotion,

  /// param[0]: id
  InputTouchUp,

  /// param[0]: id
  InputTouchDown,

  /// param[0]: x, param[1]: y
  InputTouchPosition,

  /// param[0]: gesture
  InputGesture,

  // Window events
  /// no params
  WindowClose,

  /// no params
  WindowMaximize,

  /// no params
  WindowMinimize,

  /// param[0]: width, param[1]: height
  WindowResize,

  // Custom events
  /// no params
  ActionTakeScreenshot,

  /// param[0]: fps
  ActionSettargetfps,
}
