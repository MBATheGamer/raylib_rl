#[repr(i32)]
/// Color blending modes (pre-defined)
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum BlendMode {
  /// Blend textures considering alpha (default)
  Alpha = 0,

  /// Blend textures adding colors
  Additive,

  /// Blend textures multiplying colors
  Multiplied,

  /// Blend textures adding colors (alternative)
  AddColors,

  /// Blend textures subtracting colors (alternative)
  SubtractColors,

  /// Blend premultiplied textures considering alpha
  AlphaPremultiply,

  /// Blend textures using custom src/dst factors (use rlSetBlendFactors())
  Custom,

  /// Blend textures using custom rgb/alpha separate src/dst factors (use rlSetBlendFactorsSeparate())
  CustomSeparate,
}

impl BlendMode {
  /// Begin blending mode (alpha, additive, multiplied, subtract, custom)
  pub fn blend_mode<Fn: FnOnce()>(&self, fun: Fn) {
    // BeginBlendMode(self)
    unsafe { crate::ffi::rlSetBlendMode(*self) };

    fun();

    // EndBlendMode()
    unsafe { crate::ffi::rlSetBlendMode(BlendMode::Alpha) };
  }

  /// Get next enum value
  pub fn next(self) -> Self {
    match self {
      BlendMode::Alpha => BlendMode::Additive,
      BlendMode::Additive => BlendMode::Multiplied,
      BlendMode::Multiplied => BlendMode::AddColors,
      BlendMode::AddColors => BlendMode::SubtractColors,
      BlendMode::SubtractColors => BlendMode::AlphaPremultiply,
      BlendMode::AlphaPremultiply => BlendMode::Custom,
      BlendMode::Custom => BlendMode::CustomSeparate,
      BlendMode::CustomSeparate => BlendMode::Alpha,
    }
  }
}
