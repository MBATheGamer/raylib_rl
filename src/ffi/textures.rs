use std::ffi::c_void;

use crate::{
  color::Color, image::Image, rectangle::Rectangle, render_texture::RenderTexture,
  texture::Texture, texture_filter::TextureFilter, vector2::Vector2,
};

unsafe extern "C" {
  // Image loading functions
  // pub fn LoadImage(file_name: *const i8) -> Image;
  // pub fn LoadImageRaw(file_name: *const i8, width: i32, height: i32, format: i32, header_size: i32) -> Image;
  // pub fn LoadImageAnim(file_name: *const i8, frames: *mut i32) -> Image;
  // pub fn LoadImageAnimFromMemory(file_type: *const i8, file_data: *const u8, data_size: i32, frames: *mut i32) -> Image;
  // pub fn LoadImageFromMemory(file_type: *const i8, file_data: *const u8, data_size: i32) -> Image;
  // pub fn LoadImageFromTexture(texture: Texture) -> Image;
  // pub fn LoadImageFromScreen() -> Image;
  // pub fn IsImageValid(image: Image) -> bool;
  // pub fn UnloadImage(image: Image);
  // pub fn ExportImage(image: Image, file_name: *const i8) -> bool;
  // pub fn ExportImageToMemory(image: Image, file_type: *const i8, file_size: *mut i32) -> *mut u8;
  // pub fn ExportImageAsCode(image: Image, file_name: *const i8) -> bool;

  // Image generation functions
  pub fn GenImageColor(width: i32, height: i32, color: Color) -> Image;
  // pub fn GenImageGradientLinear(width: i32, height: i32, direction: i32, start: Color, end: Color) -> Image;
  // pub fn GenImageGradientRadial(width: i32, height: i32, density: f32, inner: Color, outer: Color) -> Image;
  // pub fn GenImageGradientSquare(width: i32, height: i32, density: f32, inner: Color, outer: Color) -> Image;
  // pub fn GenImageChecked(width: i32, height: i32, checksX: i32, checksY: i32, col1: Color, col2: Color) -> Image;
  // pub fn GenImageWhiteNoise(width: i32, height: i32, factor: f32) -> Image;
  // pub fn GenImagePerlinNoise(width: i32, height: i32, offsetX: i32, offsetY: i32, scale: f32) -> Image;
  // pub fn GenImageCellular(width: i32, height: i32, tileSize: i32) -> Image;
  // pub fn GenImageText(width: i32, height: i32, text: *const i8) -> Image;

  // Image manipulation functions
  // pub fn ImageCopy(image: Image) -> Image;
  // pub fn ImageFromImage(image: Image, rec: Rectangle) -> Image;
  // pub fn ImageFromChannel(image: Image, selectedChannel: i32) -> Image;
  // pub fn ImageText(text: *const i8, font_size: i32, color: Color) -> Image;
  // pub fn ImageTextEx(font: Font, text: *const i8, font_size: f32, spacing: f32, tint: Color) -> Image;
  // pub fn ImageFormat(image: *mut Image, newFormat: i32);
  // pub fn ImageToPOT(image: *mut Image, fill: Color);
  // pub fn ImageCrop(image: *mut Image, crop: Rectangle);
  // pub fn ImageAlphaCrop(image: *mut Image, threshold: f32);
  // pub fn ImageAlphaClear(image: *mut Image, color: Color, threshold: f32);
  // pub fn ImageAlphaMask(image: *mut Image, alphaMask: Image);
  // pub fn ImageAlphaPremultiply(image: *mut Image);
  // pub fn ImageBlurGaussian(image: *mut Image, blurSize: i32);
  // pub fn ImageKernelConvolution(image: *mut Image, kernel: *const f32, kernelSize: i32);
  // pub fn ImageResize(image: *mut Image, newWidth: i32, newHeight: i32);
  // pub fn ImageResizeNN(image: *mut Image, newWidth: i32, newHeight: i32);
  // pub fn ImageResizeCanvas(image: *mut Image, newWidth: i32, newHeight: i32, offsetX: i32, offsetY: i32, fill: Color);
  // pub fn ImageMipmaps(image: *mut Image);
  // pub fn ImageDither(image: *mut Image, rBpp: i32, gBpp: i32, bBpp: i32, aBpp: i32);
  // pub fn ImageFlipVertical(image: *mut Image);
  // pub fn ImageFlipHorizontal(image: *mut Image);
  // pub fn ImageRotate(image: *mut Image, degrees: i32);
  // pub fn ImageRotateCW(image: *mut Image);
  // pub fn ImageRotateCCW(image: *mut Image);
  // pub fn ImageColorTint(image: *mut Image, color: Color);
  // pub fn ImageColorInvert(image: *mut Image);
  // pub fn ImageColorGrayscale(image: *mut Image);
  // pub fn ImageColorContrast(image: *mut Image, contrast: f32);
  // pub fn ImageColorBrightness(image: *mut Image, brightness: i32);
  // pub fn ImageColorReplace(image: *mut Image, color: Color, replace: Color);
  // pub fn LoadImageColors(image: Image) -> *mut Color;
  // pub fn LoadImagePalette(image: Image, maxPaletteSize: i32, colorCount: *mut i32) -> *mut Color;
  // pub fn UnloadImageColors(colors: *mut Color);
  // pub fn UnloadImagePalette(colors: *mut Color);
  // pub fn GetImageAlphaBorder(image: Image, threshold: f32) -> Rectangle;
  // pub fn GetImageColor(image: Image, x: i32, y: i32) -> Color;

  // Image drawing functions
  // pub fn ImageClearBackground(dst: *mut Image, color: Color);
  // pub fn ImageDrawPixel(dst: *mut Image, pos_x: i32, pos_y: i32, color: Color);
  // pub fn ImageDrawPixelV(dst: *mut Image, position: Vector2, color: Color);
  // pub fn ImageDrawLine(dst: *mut Image, start_pos_x: i32, start_pos_y: i32, end_pos_x: i32, end_pos_y: i32, color: Color);
  // pub fn ImageDrawLineV(dst: *mut Image, start: Vector2, end: Vector2, color: Color);
  // pub fn ImageDrawLineEx(dst: *mut Image, start: Vector2, end: Vector2, thick: i32, color: Color);
  // pub fn ImageDrawCircle(dst: *mut Image, center_x: i32, center_y: i32, radius: i32, color: Color);
  // pub fn ImageDrawCircleV(dst: *mut Image, center: Vector2, radius: i32, color: Color);
  // pub fn ImageDrawCircleLines(dst: *mut Image, center_x: i32, center_y: i32, radius: i32, color: Color);
  // pub fn ImageDrawCircleLinesV(dst: *mut Image, center: Vector2, radius: i32, color: Color);
  // pub fn ImageDrawRectangle(dst: *mut Image, pos_x: i32, pos_y: i32, width: i32, height: i32, color: Color);
  // pub fn ImageDrawRectangleV(dst: *mut Image, position: Vector2, size: Vector2, color: Color);
  // pub fn ImageDrawRectangleRec(dst: *mut Image, rec: Rectangle, color: Color);
  // pub fn ImageDrawRectangleLines(dst: *mut Image, rec: Rectangle, thick: i32, color: Color);
  // pub fn ImageDrawTriangle(dst: *mut Image, v1: Vector2, v2: Vector2, v3: Vector2, color: Color);
  // pub fn ImageDrawTriangleEx(dst: *mut Image, v1: Vector2, v2: Vector2, v3: Vector2, c1: Color, c2: Color, c3: Color);
  // pub fn ImageDrawTriangleLines(dst: *mut Image, v1: Vector2, v2: Vector2, v3: Vector2, color: Color);
  // pub fn ImageDrawTriangleFan(dst: *mut Image, points: *const Vector2, point_count: i32, color: Color);
  // pub fn ImageDrawTriangleStrip(dst: *mut Image, points: *const Vector2, point_count: i32, color: Color);
  // pub fn ImageDraw(dst: *mut Image, src: Image, src_rec: Rectangle, dst_rec: Rectangle, tint: Color);
  // pub fn ImageDrawText(dst: *mut Image, text: *const i8, pos_x: i32, pos_y: i32, font_size: i32, color: Color);
  // pub fn ImageDrawTextEx(dst: *mut Image, font: Font, text: *const i8, position: Vector2, font_size: f32, spacing: f32, tint: Color);

  // Texture loading functions
  pub fn LoadTexture(file_name: *const i8) -> Texture;
  pub fn LoadTextureFromImage(image: Image) -> Texture;
  // pub fn LoadTextureCubemap(image: Image, layout: i32) -> Texture;
  pub fn LoadRenderTexture(width: i32, height: i32) -> RenderTexture;
  // pub fn IsTextureValid(texture: Texture) -> bool;
  pub fn UnloadTexture(texture: Texture);
  // pub fn IsRenderTextureValid(target: RenderTexture) -> bool;
  pub fn UnloadRenderTexture(target: RenderTexture);
  pub fn UpdateTexture(texture: Texture, pixels: *const c_void);
  // pub fn UpdateTextureRec(texture: Texture, rec: Rectangle, pixels: *const c_void);

  // Texture configuration functions
  // pub fn GenTextureMipmaps(texture: *mut Texture);
  pub fn SetTextureFilter(texture: Texture, filter: TextureFilter);
  // pub fn SetTextureWrap(texture: Texture, wrap: i32);

  // Texture drawing functions
  pub fn DrawTexture(texture: Texture, pos_x: i32, pos_y: i32, tint: Color);
  // pub fn DrawTextureV(texture: Texture, position: Vector2, tint: Color);
  // pub fn DrawTextureEx(texture: Texture, position: Vector2, rotation: f32, scale: f32, tint: Color);
  pub fn DrawTextureRec(texture: Texture, source: Rectangle, position: Vector2, tint: Color);
  pub fn DrawTexturePro(
    texture: Texture,
    source: Rectangle,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
  );
  // pub fn DrawTextureNPatch(texture: Texture, n_patch_info: NPatchInfo, dest: Rectangle, origin: Vector2, rotation: f32, tint: Color);
}
