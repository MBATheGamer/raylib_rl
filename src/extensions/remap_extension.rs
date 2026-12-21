pub trait RemapExtension {
  fn remap(self, input_start: Self, input_end: Self, output_start: Self, output_end: Self) -> Self;
}

impl RemapExtension for f32 {
  fn remap(self, input_start: f32, input_end: f32, output_start: f32, output_end: f32) -> f32 {
    return (self - input_start) / (input_end - input_start) * (output_end - output_start)
      + output_start;
  }
}
