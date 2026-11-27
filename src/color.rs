#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
/// Color, 4 components, R8G8B8A8 (32bit)
pub struct Color {
  /// Color red value
  pub red: u8,

  /// Color green value
  pub green: u8,

  /// Color blue value
  pub blue: u8,

  /// Color alpha value
  pub alpha: u8,
}

impl Color {
  /// Color constructor
  pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Color {
    return Color {
      red,
      green,
      blue,
      alpha,
    };
  }

  /// Get color from hex value
  pub const fn get(hex_value: u32) -> Color {
    return Color {
      red: (hex_value >> 24 & 0xff) as u8,
      green: (hex_value >> 16 & 0xff) as u8,
      blue: (hex_value >> 8 & 0xff) as u8,
      alpha: (hex_value & 0xff) as u8,
    };
  }

  /// Get color with alpha applied, alpha goes from 0.0 to 1.0
  pub fn fade(&self, alpha: f32) -> Color {
    let alpha = alpha.clamp(0.0, 1.0);

    return Color {
      red: self.red,
      green: self.green,
      blue: self.blue,
      alpha: (alpha * 255.0) as u8,
    };
  }

  /// Get hexadecimal value for a Color (0xRRGGBBAA)
  pub fn to_int(color: &Color) -> i32 {
    return ((color.red as u32) << 24
      | (color.green as u32) << 16
      | (color.blue as u32) << 8
      | color.alpha as u32) as i32;
  }

  /// Get color normalized as float [0..1]
  pub fn normalize(color: Color) -> crate::vector4::Vector4 {
    return crate::vector4::Vector4 {
      x: color.red as f32 / 255.0,
      y: color.green as f32 / 255.0,
      z: color.blue as f32 / 255.0,
      w: color.alpha as f32 / 255.0,
    };
  }

  /// Get Color from normalized values [0..1]
  pub const fn from_normalized(normalized: crate::vector4::Vector4) -> Color {
    return Color {
      red: (normalized.x * 255.0) as u8,
      green: (normalized.y * 255.0) as u8,
      blue: (normalized.z * 255.0) as u8,
      alpha: (normalized.w * 255.0) as u8,
    };
  }

  /// Get a Color from HSV values, hue [0..360], saturation/value [0..1]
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

  /// Get color lerp interpolation between two colors, factor [0.0..1.0]
  pub fn lerp(&self, color2: Color, factor: f32) -> Color {
    let factor = factor.clamp(0.0, 1.0);

    return Color {
      red: ((1.0 - factor) * self.red as f32 + factor * color2.red as f32) as u8,
      green: ((1.0 - factor) * self.green as f32 + factor * color2.green as f32) as u8,
      blue: ((1.0 - factor) * self.blue as f32 + factor * color2.blue as f32) as u8,
      alpha: ((1.0 - factor) * self.alpha as f32 + factor * color2.alpha as f32) as u8,
    };
  }
}
