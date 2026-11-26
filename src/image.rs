use std::ffi::{c_void, CString};

use crate::{
  color::Color, font::Font, pixel_format::PixelFormat, rectangle::Rectangle, texture::Texture,
  vector2::Vector2,
};

#[derive(Clone)]
pub struct Image {
  pub(crate) raw: crate::ffi::Image,
}

impl Image {
  pub fn new<T>(data: &[T], width: i32, height: i32, mipmaps: i32, format: PixelFormat) -> Image {
    Self {
      raw: crate::ffi::Image {
        data: data.as_ptr() as *mut c_void,
        width,
        height,
        mipmaps,
        format,
      },
    }
  }

  pub fn load(file_name: &str) -> Image {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { super::ffi::LoadImage(file_name.as_ptr()) };

    return Self { raw };
  }

  pub fn load_raw(
    file_name: &str,
    width: i32,
    height: i32,
    format: PixelFormat,
    header_size: i32,
  ) -> Image {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let raw =
      unsafe { super::ffi::LoadImageRaw(file_name.as_ptr(), width, height, format, header_size) };

    return Self { raw };
  }

  pub fn load_anim(file_name: &str) -> (Image, i32) {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let mut frames = 0;

    let raw = unsafe { crate::ffi::LoadImageAnim(file_name.as_ptr(), &mut frames) };
    let image = Self { raw };

    return (image, frames);
  }

  pub fn to_texture(&self) -> Texture {
    let raw = unsafe { crate::ffi::LoadTextureFromImage(self.raw) };

    return Texture { raw };
  }

  pub fn channel(&self, selected_channel: i32) -> Image {
    let raw = unsafe { crate::ffi::ImageFromChannel(self.raw, selected_channel) };

    return Self { raw };
  }

  pub fn gen_color(width: i32, height: i32, color: Color) -> Image {
    let raw = unsafe { super::ffi::GenImageColor(width, height, color) };

    return Self { raw };
  }

  pub fn gen_gradient_linear(
    width: i32,
    height: i32,
    direction: i32,
    start: Color,
    end: Color,
  ) -> Image {
    let raw = unsafe { super::ffi::GenImageGradientLinear(width, height, direction, start, end) };

    return Self { raw };
  }

  pub fn gen_gradient_radial(
    width: i32,
    height: i32,
    density: f32,
    inner: Color,
    outer: Color,
  ) -> Image {
    let raw = unsafe { super::ffi::GenImageGradientRadial(width, height, density, inner, outer) };

    return Self { raw };
  }

  pub fn gen_gradient_square(
    width: i32,
    height: i32,
    density: f32,
    inner: Color,
    outer: Color,
  ) -> Image {
    let raw = unsafe { super::ffi::GenImageGradientSquare(width, height, density, inner, outer) };

    return Self { raw };
  }

  pub fn gen_checked(
    width: i32,
    height: i32,
    checks_x: i32,
    checks_y: i32,
    col_1: Color,
    col_2: Color,
  ) -> Image {
    let raw =
      unsafe { super::ffi::GenImageChecked(width, height, checks_x, checks_y, col_1, col_2) };

    return Self { raw };
  }

  pub fn gen_white_noise(width: i32, height: i32, factor: f32) -> Image {
    let raw = unsafe { super::ffi::GenImageWhiteNoise(width, height, factor) };

    return Self { raw };
  }

  pub fn gen_perlin_noise(
    width: i32,
    height: i32,
    offset_x: i32,
    offset_y: i32,
    scale: f32,
  ) -> Image {
    let raw = unsafe { super::ffi::GenImagePerlinNoise(width, height, offset_x, offset_y, scale) };

    return Self { raw };
  }

  pub fn gen_cellular(width: i32, height: i32, tile_size: i32) -> Image {
    let raw = unsafe { super::ffi::GenImageCellular(width, height, tile_size) };

    return Self { raw };
  }

  pub fn alpha_mask(&mut self, alpha_mask: &Image) {
    unsafe { crate::ffi::ImageAlphaMask(&mut self.raw, alpha_mask.raw) };
  }

  pub fn kernel_convolution(&mut self, kernel: &[f32]) {
    unsafe {
      crate::ffi::ImageKernelConvolution(&mut self.raw, kernel.as_ptr(), kernel.len() as i32)
    }
  }

  pub fn is_valid(&self) -> bool {
    unsafe { crate::ffi::IsImageValid(self.raw) }
  }

  pub fn data(&self, count: usize) -> *const c_void {
    return unsafe { self.raw.data.add(count) };
  }

  pub fn width(&self) -> i32 {
    return self.raw.width;
  }

  pub fn height(&self) -> i32 {
    return self.raw.height;
  }

  pub fn copy(&self) -> Image {
    let raw = unsafe { crate::ffi::ImageCopy(self.raw) };

    return Image { raw };
  }

  pub fn format(&mut self, new_format: PixelFormat) {
    unsafe { crate::ffi::ImageFormat(&mut self.raw, new_format) }
  }

  pub fn crop(&mut self, crop: Rectangle) {
    unsafe { super::ffi::ImageCrop(&mut self.raw, crop) }
  }

  pub fn blur_gaussian(&mut self, blur_size: i32) {
    unsafe { crate::ffi::ImageBlurGaussian(&mut self.raw, blur_size) }
  }

  pub fn resize(&mut self, new_width: i32, new_height: i32) {
    unsafe { super::ffi::ImageResize(&mut self.raw, new_width, new_height) }
  }

  pub fn flip_vertical(&mut self) {
    unsafe { super::ffi::ImageFlipVertical(&mut self.raw) }
  }

  pub fn flip_horizontal(&mut self) {
    unsafe { super::ffi::ImageFlipHorizontal(&mut self.raw) }
  }

  pub fn rotate(&mut self, degrees: i32) {
    unsafe { crate::ffi::ImageRotate(&mut self.raw, degrees) };
  }

  pub fn color_tint(&mut self, color: Color) {
    unsafe { crate::ffi::ImageColorTint(&mut self.raw, color) }
  }

  pub fn color_invert(&mut self) {
    unsafe { crate::ffi::ImageColorInvert(&mut self.raw) }
  }

  pub fn color_grayscale(&mut self) {
    unsafe { crate::ffi::ImageColorGrayscale(&mut self.raw) }
  }

  pub fn color_contrast(&mut self, contrast: f32) {
    unsafe { crate::ffi::ImageColorContrast(&mut self.raw, contrast) }
  }

  pub fn color_brightness(&mut self, brightness: i32) {
    unsafe { crate::ffi::ImageColorBrightness(&mut self.raw, brightness) }
  }

  pub fn to_colors(&self) -> Vec<Color> {
    let ptr = unsafe { crate::ffi::LoadImageColors(self.raw) };

    unsafe {
      Vec::from_raw_parts(
        ptr,
        (self.raw.width * self.raw.height) as usize,
        (self.raw.width * self.raw.height) as usize,
      )
    }
  }

  pub fn get_color(&self, x: i32, y: i32) -> Color {
    return unsafe { crate::ffi::GetImageColor(self.raw, x, y) };
  }

  pub fn export(&self, file_name: &str) -> bool {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::ExportImage(self.raw, file_name.as_ptr()) }
  }

  pub fn clear_background(&mut self, color: Color) {
    unsafe { crate::ffi::ImageClearBackground(&mut self.raw, color) }
  }

  pub fn draw(&mut self, src: Image, src_rec: Rectangle, dst_rec: Rectangle, tint: Color) {
    unsafe { super::ffi::ImageDraw(&mut self.raw, src.raw, src_rec, dst_rec, tint) }
  }

  pub fn draw_pixel(&mut self, pos_x: i32, pos_y: i32, color: Color) {
    unsafe { crate::ffi::ImageDrawPixel(&mut self.raw, pos_x, pos_y, color) };
  }

  pub fn draw_circle_border(&mut self, center: Vector2, radius: i32, color: Color) {
    unsafe { crate::ffi::ImageDrawCircleLinesV(&mut self.raw, center, radius, color) }
  }

  pub fn draw_rectangle(&mut self, rectangle: Rectangle, color: Color) {
    unsafe { crate::ffi::ImageDrawRectangleRec(&mut self.raw, rectangle, color) }
  }

  pub fn draw_text_ex(
    &mut self,
    font: Font,
    text: &str,
    position: Vector2,
    font_size: f32,
    spacing: f32,
    tint: Color,
  ) {
    let text = CString::new(text).expect("[ERROR] Expecting a valid string");

    unsafe {
      crate::ffi::ImageDrawTextEx(
        &mut self.raw,
        font.raw,
        text.as_ptr(),
        position,
        font_size,
        spacing,
        tint,
      )
    }
  }
}

impl Drop for Image {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadImage(self.raw) }
  }
}
