use crate::vector4::Vector4;

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Color {
  pub red: u8,
  pub green: u8,
  pub blue: u8,
  pub alpha: u8,
}

impl Color {
  pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Color {
    return Color {
      red,
      green,
      blue,
      alpha,
    };
  }

  pub const fn from_normalized(normalized: Vector4) -> Color {
    return Color {
      red: (normalized.x * 255.0) as u8,
      green: (normalized.y * 255.0) as u8,
      blue: (normalized.z * 255.0) as u8,
      alpha: (normalized.w * 255.0) as u8,
    };
  }

  pub fn fade(&self, alpha: f32) -> Color {
    let alpha = if alpha < 0.0 {
      0.0
    } else if alpha > 1.0 {
      1.0
    } else {
      alpha
    };

    return Color {
      red: self.red,
      green: self.green,
      blue: self.blue,
      alpha: (alpha * 255.0) as u8,
    };
  }
}
