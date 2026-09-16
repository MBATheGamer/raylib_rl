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

  pub fn from_hsv(hue: f32, saturation: f32, value: f32) -> Color {
    let mut color = Color {
      red: 0,
      green: 0,
      blue: 0,
      alpha: 255,
    };

    // Red channel
    let mut k = (5.0 + hue / 60.0) % 6.0;
    let mut t = 4.0 - k;
    k = if t < k { t } else { k };
    k = if k < 1.0 { k } else { 1.0 };
    k = if k > 0.0 { k } else { 0.0 };
    color.red = ((value - value * saturation * k) * 255.0) as u8;

    // Green channel
    k = (3.0 + hue / 60.0) % 6.0;
    t = 4.0 - k;
    k = if t < k { t } else { k };
    k = if k < 1.0 { k } else { 1.0 };
    k = if k > 0.0 { k } else { 0.0 };
    color.green = ((value - value * saturation * k) * 255.0) as u8;

    // Blue channel
    k = (1.0 + hue / 60.0) % 6.0;
    t = 4.0 - k;
    k = if t < k { t } else { k };
    k = if k < 1.0 { k } else { 1.0 };
    k = if k > 0.0 { k } else { 0.0 };
    color.blue = ((value - value * saturation * k) * 255.0) as u8;

    return color;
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

  pub fn lerp(&self, color2: Color, factor: f32) -> Color {
    let mut color = Color {
      red: 0,
      green: 0,
      blue: 0,
      alpha: 0,
    };

    let factor = if factor < 0.0 {
      0.0
    } else if factor > 1.0 {
      1.0
    } else {
      factor
    };

    color.red = ((1.0 - factor) * self.red as f32 + factor * color2.red as f32) as u8;
    color.green = ((1.0 - factor) * self.green as f32 + factor * color2.green as f32) as u8;
    color.blue = ((1.0 - factor) * self.blue as f32 + factor * color2.blue as f32) as u8;
    color.alpha = ((1.0 - factor) * self.alpha as f32 + factor * color2.alpha as f32) as u8;

    return color;
  }
}
