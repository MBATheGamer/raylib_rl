use std::ffi::{c_void, CString};

use crate::{
  color::Color, font::Font, pixel_format::PixelFormat, rectangle::Rectangle, texture::Texture,
  vector2::Vector2,
};

#[repr(C)]
#[derive(Clone)]
pub struct Image {
  data: *mut c_void,
  width: i32,
  height: i32,
  mipmaps: i32,
  format: PixelFormat,
}

impl Image {
  pub fn new<T>(data: &[T], width: i32, height: i32, mipmaps: i32, format: PixelFormat) -> Image {
    Self {
      data: data.as_ptr() as *mut c_void,
      width,
      height,
      mipmaps,
      format,
    }
  }

  pub fn load(file_name: &str) -> Image {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    unsafe { super::ffi::LoadImage(file_name.as_ptr()) }
  }

  pub fn load_raw(
    file_name: &str,
    width: i32,
    height: i32,
    format: PixelFormat,
    header_size: i32,
  ) -> Image {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    unsafe { super::ffi::LoadImageRaw(file_name.as_ptr(), width, height, format, header_size) }
  }

  pub fn load_from_texture(texture: Texture) -> Image {
    unsafe { super::ffi::LoadImageFromTexture(texture) }
  }

  pub fn load_anim(file_name: &str) -> (Image, i32) {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let mut frames = 0;

    let image = unsafe { crate::ffi::LoadImageAnim(file_name.as_ptr(), &mut frames) };

    return (image, frames);
  }

  pub fn from_channel(image: Image, selected_channel: i32) -> Image {
    return unsafe { crate::ffi::ImageFromChannel(image, selected_channel) };
  }

  pub fn gen_color(width: i32, height: i32, color: Color) -> Image {
    unsafe { super::ffi::GenImageColor(width, height, color) }
  }

  pub fn gen_gradient_linear(
    width: i32,
    height: i32,
    direction: i32,
    start: Color,
    end: Color,
  ) -> Image {
    unsafe { super::ffi::GenImageGradientLinear(width, height, direction, start, end) }
  }

  pub fn gen_gradient_radial(
    width: i32,
    height: i32,
    density: f32,
    inner: Color,
    outer: Color,
  ) -> Image {
    unsafe { super::ffi::GenImageGradientRadial(width, height, density, inner, outer) }
  }

  pub fn gen_gradient_square(
    width: i32,
    height: i32,
    density: f32,
    inner: Color,
    outer: Color,
  ) -> Image {
    unsafe { super::ffi::GenImageGradientSquare(width, height, density, inner, outer) }
  }

  pub fn gen_checked(
    width: i32,
    height: i32,
    checks_x: i32,
    checks_y: i32,
    col_1: Color,
    col_2: Color,
  ) -> Image {
    unsafe { super::ffi::GenImageChecked(width, height, checks_x, checks_y, col_1, col_2) }
  }

  pub fn gen_white_noise(width: i32, height: i32, factor: f32) -> Image {
    unsafe { super::ffi::GenImageWhiteNoise(width, height, factor) }
  }

  pub fn gen_perlin_noise(
    width: i32,
    height: i32,
    offset_x: i32,
    offset_y: i32,
    scale: f32,
  ) -> Image {
    unsafe { super::ffi::GenImagePerlinNoise(width, height, offset_x, offset_y, scale) }
  }

  pub fn gen_cellular(width: i32, height: i32, tile_size: i32) -> Image {
    unsafe { super::ffi::GenImageCellular(width, height, tile_size) }
  }

  pub fn alpha_mask(&mut self, alpha_mask: Image) {
    unsafe { crate::ffi::ImageAlphaMask(self, alpha_mask.clone()) };
  }

  pub fn kernel_convolution(&mut self, kernel: &[f32]) {
    unsafe { crate::ffi::ImageKernelConvolution(self, kernel.as_ptr(), kernel.len() as i32) }
  }

  pub fn is_valid(&self) -> bool {
    unsafe { crate::ffi::IsImageValid(self.clone()) }
  }

  pub fn data(&self, count: usize) -> *const c_void {
    return unsafe { self.data.add(count) };
  }

  pub fn width(&self) -> i32 {
    self.width
  }

  pub fn height(&self) -> i32 {
    self.height
  }

  pub fn copy(&self) -> Image {
    unsafe { crate::ffi::ImageCopy(self.clone()) }
  }

  pub fn format(&mut self, new_format: PixelFormat) {
    unsafe { crate::ffi::ImageFormat(self, new_format) }
  }

  pub fn crop(&mut self, crop: Rectangle) {
    unsafe { super::ffi::ImageCrop(self, crop) }
  }

  pub fn blur_gaussian(&mut self, blur_size: i32) {
    unsafe { crate::ffi::ImageBlurGaussian(self, blur_size) }
  }

  pub fn resize(&mut self, new_width: i32, new_height: i32) {
    unsafe { super::ffi::ImageResize(self, new_width, new_height) }
  }

  pub fn flip_vertical(&mut self) {
    unsafe { super::ffi::ImageFlipVertical(self) }
  }

  pub fn flip_horizontal(&mut self) {
    unsafe { super::ffi::ImageFlipHorizontal(self) }
  }

  pub fn color_tint(&mut self, color: Color) {
    unsafe { crate::ffi::ImageColorTint(self, color) }
  }

  pub fn color_invert(&mut self) {
    unsafe { crate::ffi::ImageColorInvert(self) }
  }

  pub fn color_grayscale(&mut self) {
    unsafe { crate::ffi::ImageColorGrayscale(self) }
  }

  pub fn color_contrast(&mut self, contrast: f32) {
    unsafe { crate::ffi::ImageColorContrast(self, contrast) }
  }

  pub fn color_brightness(&mut self, brightness: i32) {
    unsafe { crate::ffi::ImageColorBrightness(self, brightness) }
  }

  pub fn to_colors(&self) -> Vec<Color> {
    let ptr = unsafe { crate::ffi::LoadImageColors(self.clone()) };

    unsafe {
      Vec::from_raw_parts(
        ptr,
        (self.width * self.height) as usize,
        (self.width * self.height) as usize,
      )
    }
  }

  pub fn export(&self, file_name: &str) -> bool {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::ExportImage(self.clone(), file_name.as_ptr()) }
  }

  pub fn draw(&mut self, src: Image, src_rec: Rectangle, dst_rec: Rectangle, tint: Color) {
    unsafe { super::ffi::ImageDraw(self, src, src_rec, dst_rec, tint) }
  }

  pub fn draw_pixel(&mut self, pos_x: i32, pos_y: i32, color: Color) {
    unsafe { crate::ffi::ImageDrawPixel(self, pos_x, pos_y, color) };
  }

  pub fn draw_circle_border(&mut self, center: Vector2, radius: i32, color: Color) {
    unsafe { crate::ffi::ImageDrawCircleLinesV(self, center, radius, color) }
  }

  pub fn draw_rectangle(&mut self, rectangle: Rectangle, color: Color) {
    unsafe { crate::ffi::ImageDrawRectangleRec(self, rectangle, color) }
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
        self,
        font,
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
    unsafe { crate::ffi::UnloadImage(self.clone()) }
  }
}
