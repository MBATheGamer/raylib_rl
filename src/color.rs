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
  pub fn to_int(&self) -> i32 {
    return ((self.red as u32) << 24
      | (self.green as u32) << 16
      | (self.blue as u32) << 8
      | self.alpha as u32) as i32;
  }

  /// Get color normalized as float [0..1]
  pub fn normalize(&self) -> crate::vector4::Vector4 {
    return crate::vector4::Vector4 {
      x: self.red as f32 / 255.0,
      y: self.green as f32 / 255.0,
      z: self.blue as f32 / 255.0,
      w: self.alpha as f32 / 255.0,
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

  /// Get HSV values for a Color, hue [0..360], saturation/value [0..1]
  pub fn to_hsv(&self) -> crate::vector3::Vector3 {
    let mut hsv = crate::vector3::Vector3::zero();
    let rgb = crate::vector3::Vector3::new(
      self.red as f32 / 255.0,
      self.green as f32 / 255.0,
      self.blue as f32 / 255.0,
    );

    let min = rgb.x.min(rgb.y).min(rgb.z);

    let max = rgb.x.max(rgb.y).max(rgb.z);

    hsv.z = max; // Value
    let delta = max - min;

    if delta < 0.00001 {
      hsv.y = 0.0;
      hsv.x = 0.0; // Undefined, maybe NAN?
      return hsv;
    }

    if max > 0.0 {
      // NOTE: If max is 0, this divide would cause a crash
      hsv.y = delta / max; // Saturation
    } else {
      // NOTE: If max is 0, then r = g = b = 0, s = 0, h is undefined
      hsv.y = 0.0;
      hsv.x = f32::NAN; // Undefined
      return hsv;
    }

    // NOTE: Comparing float values could not work properly
    if rgb.x >= max {
      hsv.x = (rgb.y - rgb.z) / delta; // Between yellow & magenta
    } else {
      if rgb.y >= max {
        hsv.x = 2.0 + (rgb.z - rgb.x) / delta; // Between cyan & yellow
      } else {
        hsv.x = 4.0 + (rgb.x - rgb.y) / delta; // Between magenta & cyan
      }
    }

    hsv.x *= 60.0; // Convert to degrees

    if hsv.x < 0.0 {
      hsv.x += 360.0;
    }

    return hsv;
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

  /// Get color multiplied with another color
  pub fn tint(&self, tint: Color) -> Color {
    return Color {
      red: (self.red as i32 * tint.red as i32 / 255) as u8,
      green: (self.green as i32 * tint.green as i32 / 255) as u8,
      blue: (self.blue as i32 * tint.blue as i32 / 255) as u8,
      alpha: (self.alpha as i32 * tint.alpha as i32 / 255) as u8,
    };
  }

  /// Get color with brightness correction, brightness factor goes from -1.0 to 1.0
  pub fn brightness(&self, mut factor: f32) -> Color {
    if factor > 1.0 {
      factor = 1.0;
    } else if factor < -1.0 {
      factor = -1.0;
    }

    let mut red = self.red as f32;
    let mut green = self.green as f32;
    let mut blue = self.blue as f32;

    if factor < 0.0 {
      factor = 1.0 + factor;
      red *= factor;
      green *= factor;
      blue *= factor;
    } else {
      red = (255.0 - red) * factor + red;
      green = (255.0 - green) * factor + green;
      blue = (255.0 - blue) * factor + blue;
    }

    return Color {
      red: red as u8,
      green: green as u8,
      blue: blue as u8,
      alpha: self.alpha,
    };
  }

  /// Get color with contrast correction, contrast values between -1.0 and 1.0
  pub fn contrast(&self, mut contrast: f32) -> Color {
    // Color result = color;

    if contrast < -1.0 {
      contrast = -1.0;
    } else if contrast > 1.0 {
      contrast = 1.0;
    }

    contrast = 1.0 + contrast;
    contrast *= contrast;

    let mut red = ((self.red as f32 / 255.0 - 0.5) * contrast + 0.5) * 255.0;
    red = red.clamp(0.0, 255.0);

    let mut green = ((self.green as f32 / 255.0 - 0.5) * contrast + 0.5) * 255.0;
    green = green.clamp(0.0, 255.0);

    let mut blue = ((self.blue as f32 / 255.0 - 0.5) * contrast + 0.5) * 255.0;
    blue = blue.clamp(0.0, 255.0);

    return Color {
      red: red as u8,
      green: green as u8,
      blue: blue as u8,
      alpha: self.alpha,
    };
  }

  /// Get color with alpha applied, alpha goes from 0.0 to 1.0
  pub fn alpha(&self, alpha: f32) -> Color {
    return Color {
      red: self.red,
      green: self.green,
      blue: self.blue,
      alpha: (255.0 * alpha.clamp(0.0, 1.0)) as u8,
    };
  }

  /// Get src alpha-blended into dst color with tint
  pub fn alpha_blend(&self, mut src: Color, tint: Color) -> Color {
    let mut result = crate::colors::WHITE;

    // Apply color tint to source color
    src.red = ((src.red as u32 * (tint.red as u32 + 1)) >> 8) as u8;
    src.green = ((src.green as u32 * (tint.green as u32 + 1)) >> 8) as u8;
    src.blue = ((src.blue as u32 * (tint.blue as u32 + 1)) >> 8) as u8;
    src.alpha = ((src.alpha as u32 * (tint.alpha as u32 + 1)) >> 8) as u8;

    if src.alpha == 0 {
      return *self;
    } else if src.alpha == 255 {
      return src;
    } else {
      let alpha = src.alpha as u32 + 1; // Shifting by 8 (dividing by 256), so need to take that excess into account
      result.alpha = ((alpha * 256 + self.alpha as u32 * (256 - alpha)) >> 8) as u8;

      if result.alpha > 0 {
        result.red = (((src.red as u32 * alpha * 256
          + self.red as u32 * self.alpha as u32 * (256 - alpha))
          / result.alpha as u32)
          >> 8) as u8;
        result.green = (((src.green as u32 * alpha * 256
          + self.green as u32 * self.alpha as u32 * (256 - alpha))
          / result.alpha as u32)
          >> 8) as u8;
        result.blue = (((src.blue as u32 * alpha * 256
          + self.blue as u32 * self.alpha as u32 * (256 - alpha))
          / result.alpha as u32)
          >> 8) as u8;
      }
    }

    return result;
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

  // Get Color structure from hexadecimal value
  pub const fn get(hex_value: u32) -> Color {
    return Color {
      red: (hex_value >> 24) as u8 & 0xff,
      green: (hex_value >> 16) as u8 & 0xff,
      blue: (hex_value >> 8) as u8 & 0xff,
      alpha: hex_value as u8 & 0xff,
    };
  }
}
