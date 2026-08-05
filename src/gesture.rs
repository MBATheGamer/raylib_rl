/// Gesture
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, PartialOrd)]
/// NOTE: Provided as bit-wise flags to enable only desired gestures
pub enum Gesture {
  /// No gesture
  None = 0,

  /// Tap gesture
  Tap = 1,

  /// Double tap gesture
  DoubleTap = 2,

  /// Hold gesture
  Hold = 4,

  /// Drag gesture
  Drag = 8,

  /// Swipe right gesture
  SwipeRight = 16,

  /// Swipe left gesture
  SwipeLeft = 32,

  /// Swipe up gesture
  SwipeUp = 64,

  /// Swipe down gesture
  SwipeDown = 128,

  /// Pinch in gesture
  PinchIn = 256,

  /// Pinch out gesture
  PinchOut = 512,
}

impl Gesture {
  pub fn get_detected() -> Gesture {
    let detected = unsafe { crate::ffi::GetGestureDetected() };

    return match detected {
      1 => Gesture::Tap,
      2 => Gesture::DoubleTap,
      4 => Gesture::Hold,
      8 => Gesture::Drag,
      16 => Gesture::SwipeRight,
      32 => Gesture::SwipeLeft,
      64 => Gesture::SwipeUp,
      128 => Gesture::SwipeDown,
      256 => Gesture::PinchIn,
      512 => Gesture::PinchOut,
      _ => Gesture::None,
    };
  }

  pub fn get_drag_angle() -> f32 {
    return unsafe { crate::ffi::GetGestureDragAngle() };
  }

  pub fn get_pinch_angle() -> f32 {
    return unsafe { crate::ffi::GetGesturePinchAngle() };
  }

  pub fn is_detected(&self) -> bool {
    unsafe { crate::ffi::IsGestureDetected(*self) }
  }
}
