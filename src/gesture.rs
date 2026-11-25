/// Gesture
#[repr(u32)]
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
  /// Enable a set of gestures using flags
  pub fn set_enabled(flags: &[Gesture]) {
    let mut sum = 0u32;

    for flag in flags {
      sum = *flag | sum;
    }

    unsafe { crate::ffi::SetGesturesEnabled(sum) };
  }

  /// Check if gesture has been detected
  pub fn is_detected(&self) -> bool {
    return unsafe { crate::ffi::IsGestureDetected(*self) };
  }

  /// Get latest detected gesture
  pub fn detected() -> Gesture {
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

  /// Get gesture hold time in seconds
  pub fn hold_duration() -> f32 {
    return unsafe { crate::ffi::GetGestureHoldDuration() };
  }

  /// Get gesture drag vector
  pub fn drag_vector() -> crate::prelude::Vector2 {
    return unsafe { crate::ffi::GetGestureDragVector() };
  }

  /// Get gesture drag angle
  pub fn drag_angle() -> f32 {
    return unsafe { crate::ffi::GetGestureDragAngle() };
  }

  /// Get gesture pinch delta
  pub fn pinch_vector() -> crate::prelude::Vector2 {
    return unsafe { crate::ffi::GetGesturePinchVector() };
  }

  /// Get gesture pinch angle
  pub fn pinch_angle() -> f32 {
    return unsafe { crate::ffi::GetGesturePinchAngle() };
  }
}

impl std::ops::BitOr<u32> for Gesture {
  type Output = u32;

  fn bitor(self, rhs: u32) -> u32 {
    self as u32 | rhs
  }
}
