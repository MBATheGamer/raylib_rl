unsafe extern "C" {
  // Image loading functions
  pub fn LoadImage(file_name: *const i8) -> super::Image;
  pub fn LoadImageRaw(
    file_name: *const i8,
    width: i32,
    height: i32,
    format: crate::pixel_format::PixelFormat,
    header_size: i32,
  ) -> super::Image;
  pub fn LoadImageAnim(file_name: *const i8, frames: *mut i32) -> super::Image;
  // pub fn LoadImageAnimFromMemory(file_type: *const i8, file_data: *const u8, data_size: i32, frames: *mut i32) -> Image;
  // pub fn LoadImageFromMemory(file_type: *const i8, file_data: *const u8, data_size: i32) -> Image;
  pub fn LoadImageFromTexture(texture: super::Texture) -> super::Image;
  // pub fn LoadImageFromScreen() -> Image;
  pub fn IsImageValid(image: super::Image) -> bool;
  pub fn UnloadImage(image: super::Image);
  pub fn ExportImage(image: super::Image, file_name: *const i8) -> bool;
  // pub fn ExportImageToMemory(image: Image, file_type: *const i8, file_size: *mut i32) -> *mut u8;
  // pub fn ExportImageAsCode(image: Image, file_name: *const i8) -> bool;

  // Image generation functions
  pub fn GenImageColor(width: i32, height: i32, color: crate::color::Color) -> super::Image;
  pub fn GenImageGradientLinear(
    width: i32,
    height: i32,
    direction: i32,
    start: crate::color::Color,
    end: crate::color::Color,
  ) -> super::Image;
  pub fn GenImageGradientRadial(
    width: i32,
    height: i32,
    density: f32,
    inner: crate::color::Color,
    outer: crate::color::Color,
  ) -> super::Image;
  pub fn GenImageGradientSquare(
    width: i32,
    height: i32,
    density: f32,
    inner: crate::color::Color,
    outer: crate::color::Color,
  ) -> super::Image;
  pub fn GenImageChecked(
    width: i32,
    height: i32,
    checks_x: i32,
    checks_y: i32,
    col_1: crate::color::Color,
    col_2: crate::color::Color,
  ) -> super::Image;
  pub fn GenImageWhiteNoise(width: i32, height: i32, factor: f32) -> super::Image;
  pub fn GenImagePerlinNoise(
    width: i32,
    height: i32,
    offset_x: i32,
    offset_y: i32,
    scale: f32,
  ) -> super::Image;
  pub fn GenImageCellular(width: i32, height: i32, tile_size: i32) -> super::Image;
  // pub fn GenImageText(width: i32, height: i32, text: *const i8) -> Image;

  // Image manipulation functions
  pub fn ImageCopy(image: super::Image) -> super::Image;
  // pub fn ImageFromImage(image: Image, rec: Rectangle) -> Image;
  pub fn ImageFromChannel(image: super::Image, selected_channel: i32) -> super::Image;
  // pub fn ImageText(text: *const i8, font_size: i32, color: Color) -> Image;
  // pub fn ImageTextEx(font: Font, text: *const i8, font_size: f32, spacing: f32, tint: Color) -> Image;
  pub fn ImageFormat(image: *mut super::Image, new_format: crate::pixel_format::PixelFormat);
  // pub fn ImageToPOT(image: *mut Image, fill: Color);
  pub fn ImageCrop(image: *mut super::Image, crop: crate::rectangle::Rectangle);
  // pub fn ImageAlphaCrop(image: *mut Image, threshold: f32);
  // pub fn ImageAlphaClear(image: *mut Image, color: Color, threshold: f32);
  pub fn ImageAlphaMask(image: *mut super::Image, alpha_mask: super::Image);
  // pub fn ImageAlphaPremultiply(image: *mut Image);
  pub fn ImageBlurGaussian(image: *mut super::Image, blur_size: i32);
  pub fn ImageKernelConvolution(image: *mut super::Image, kernel: *const f32, kernelSize: i32);
  pub fn ImageResize(image: *mut super::Image, new_width: i32, new_height: i32);
  // pub fn ImageResizeNN(image: *mut Image, newWidth: i32, newHeight: i32);
  // pub fn ImageResizeCanvas(image: *mut Image, newWidth: i32, newHeight: i32, offsetX: i32, offsetY: i32, fill: Color);
  // pub fn ImageMipmaps(image: *mut Image);
  // pub fn ImageDither(image: *mut Image, rBpp: i32, gBpp: i32, bBpp: i32, aBpp: i32);
  pub fn ImageFlipVertical(image: *mut super::Image);
  pub fn ImageFlipHorizontal(image: *mut super::Image);
  pub fn ImageRotate(image: *mut super::Image, degrees: i32);
  // pub fn ImageRotateCW(image: *mut Image);
  // pub fn ImageRotateCCW(image: *mut Image);
  pub fn ImageColorTint(image: *mut super::Image, color: crate::color::Color);
  pub fn ImageColorInvert(image: *mut super::Image);
  pub fn ImageColorGrayscale(image: *mut super::Image);
  pub fn ImageColorContrast(image: *mut super::Image, contrast: i32);
  pub fn ImageColorBrightness(image: *mut super::Image, brightness: i32);
  // pub fn ImageColorReplace(image: *mut Image, color: Color, replace: Color);
  pub fn LoadImageColors(image: super::Image) -> *mut crate::color::Color;
  // pub fn LoadImagePalette(image: Image, maxPaletteSize: i32, color_count: *mut i32) -> *mut Color;
  // pub fn UnloadImageColors(colors: *mut Color);
  // pub fn UnloadImagePalette(colors: *mut Color);
  // pub fn GetImageAlphaBorder(image: Image, threshold: f32) -> Rectangle;
  pub fn GetImageColor(image: super::Image, x: i32, y: i32) -> crate::color::Color;

  // Image drawing functions
  pub fn ImageClearBackground(dst: *mut super::Image, color: crate::color::Color);
  pub fn ImageDrawPixel(dst: *mut super::Image, pos_x: i32, pos_y: i32, color: crate::color::Color);
  // pub fn ImageDrawPixelV(dst: *mut Image, position: Vector2, color: Color);
  // pub fn ImageDrawLine(dst: *mut Image, start_pos_x: i32, start_pos_y: i32, end_pos_x: i32, end_pos_y: i32, color: Color);
  // pub fn ImageDrawLineV(dst: *mut Image, start: Vector2, end: Vector2, color: Color);
  // pub fn ImageDrawLineEx(dst: *mut Image, start: Vector2, end: Vector2, thick: i32, color: Color);
  // pub fn ImageDrawLineStrip(dst: *mut Image, points: *const Vector2, pointCount: i32, color: Color);
  // pub fn ImageDrawTriangle(dst: *mut Image, v1: Vector2, v2: Vector2, v3: Vector2, color: Color);
  // pub fn ImageDrawTriangleGradient(dst: *mut Image, v1: Vector2, v2: Vector2, v3: Vector2, c1: Color, c2: Color, c3: Color);
  // pub fn ImageDrawTriangleLines(dst: *mut Image, v1: Vector2, v2: Vector2, v3: Vector2, color: Color);
  // pub fn ImageDrawTriangleFan(dst: *mut Image, points: *const Vector2, point_count: i32, color: Color);
  // pub fn ImageDrawTriangleStrip(dst: *mut Image, points: *const Vector2, point_count: i32, color: Color);
  // pub fn ImageDrawRectangle(dst: *mut Image, posX: i32, posY: i32, width: i32, height: i32, color: Color);
  // pub fn ImageDrawRectangleV(dst: *mut Image, position: Vector2, size: Vector2, color: Color);
  pub fn ImageDrawRectangleRec(
    dst: *mut super::Image,
    rec: crate::rectangle::Rectangle,
    color: crate::color::Color,
  );
  // pub fn ImageDrawRectanglePro(dst: *mut Image, rec: Rectangle, origin: Vector2, rotation: f32, color: Color);
  // pub fn ImageDrawRectangleLines(dst: *mut Image, posX: i32, posY: i32, width: i32, height: i32, color: Color);
  // pub fn ImageDrawRectangleLinesEx(dst: *mut Image, rec: Rectangle, thick: i32, color: Color);
  // pub fn ImageDrawRectangleGradientEx(dst: *mut Image, rec: Rectangle, col1: Color, col2: Color, col3: Color, col4: Color);
  // pub fn ImageDrawCircle(dst: *mut Image, centerX: i32, centerY: i32, radius: i32, color: Color);
  // pub fn ImageDrawCircleV(dst: *mut Image, center: Vector2, radius: i32, color: Color);
  pub fn ImageDrawCircleLines(
    dst: *mut super::Image,
    centerX: i32,
    centerY: i32,
    radius: i32,
    color: crate::color::Color,
  );
  // pub fn ImageDrawCircleLinesV(dst: *mut Image, center: Vector2, radius: i32, color: Color);
  // pub fn ImageDrawCircleGradient(dst: *mut Image, center: Vector2, radius: f32, inner: Color, outer: Color);

  // pub fn ImageDrawImage(dst: *mut Image, src: Image, posX: i32, posY: i32, tint: Color);
  // pub fn ImageDrawImageEx(dst: *mut Image, src: Image, position: Vector2, rotation: f32, scale: f32, tint: Color);
  // pub fn ImageDrawImageRec(dst: *mut Image, src: Image, srcRec: Rectangle, position: Vector2, tint: Color);
  // pub fn ImageDrawImagePro(dst: *mut Image, src: Image, srcRec: Rectangle, dstRec: Rectangle, origin: Vector2, rotation: f32, tint: Color);
  // pub fn ImageDrawText(dst: *mut Image, text: *const i8, posX: i32, posY: i32, font_size: i32, color: Color);
  pub fn ImageDrawTextEx(
    dst: *mut super::Image,
    font: super::Font,
    text: *const i8,
    position: crate::vector2::Vector2,
    font_size: f32,
    spacing: f32,
    tint: crate::color::Color,
  );
  // pub fn ImageDrawTextPro(dst: *mut Image, font: Font, text: *const i8, position: Vector2, origin: Vector2, rotation: f32, font_size: f32, spacing: f32, tint: Color);

  // Texture loading functions
  // NOTE: These functions require GPU access
  pub fn LoadTexture(file_name: *const i8) -> super::Texture;
  pub fn LoadTextureFromImage(image: super::Image) -> super::Texture;
  // pub fn LoadTextureCubemap(image: Image, layout: i32) -> Texture;
  pub fn LoadRenderTexture(width: i32, height: i32) -> super::RenderTexture;
  // pub fn LoadRenderTextureEx(width: i32, height: i32, format: i32) -> RenderTexture;
  pub fn IsTextureValid(texture: super::Texture) -> bool;
  pub fn UnloadTexture(texture: super::Texture);
  // pub fn IsRenderTextureValid(target: RenderTexture) -> bool;
  pub fn UnloadRenderTexture(target: super::RenderTexture);
  pub fn UpdateTexture(texture: super::Texture, pixels: *const std::ffi::c_void);
  // pub fn UpdateTextureRec(texture: Texture, rec: Rectangle, pixels: *const c_void);

  // Texture configuration functions
  pub fn GenTextureMipmaps(texture: *mut super::Texture);
  pub fn SetTextureFilter(texture: super::Texture, filter: crate::texture_filter::TextureFilter);
  pub fn SetTextureWrap(texture: super::Texture, wrap: crate::texture_wrap::TextureWrap);

  // Texture drawing functions
  pub fn DrawTexture(texture: super::Texture, pos_x: i32, pos_y: i32, tint: crate::color::Color);
  // pub fn DrawTextureV(texture: Texture, position: Vector2, tint: Color);
  pub fn DrawTextureEx(
    texture: super::Texture,
    position: crate::vector2::Vector2,
    rotation: f32,
    scale: f32,
    tint: crate::color::Color,
  );
  pub fn DrawTextureRec(
    texture: super::Texture,
    rec: crate::rectangle::Rectangle,
    position: crate::vector2::Vector2,
    tint: crate::color::Color,
  );
  pub fn DrawTexturePro(
    texture: super::Texture,
    source: crate::rectangle::Rectangle,
    dest: crate::rectangle::Rectangle,
    origin: crate::vector2::Vector2,
    rotation: f32,
    tint: crate::color::Color,
  );
  pub fn DrawTextureNPatch(
    texture: super::Texture,
    n_patch_info: crate::n_patch_info::NPatchInfo,
    dest: crate::rectangle::Rectangle,
    origin: crate::vector2::Vector2,
    rotation: f32,
    tint: crate::color::Color,
  );

  // Color/pixel related functions
  // pub fn ColorIsEqual(col1: Color, col2: Color) -> bool;
  // pub fn Fade(color: Color, alpha: f32) -> Color;
  // pub fn ColorToInt(color: Color) -> i32;
  // pub fn ColorNormalize(color: Color) -> Vector4;
  // pub fn ColorFromNormalized(normalized: Vector4) -> Color;
  // pub fn ColorToHSV(color: Color) -> Vector3;
  // pub fn ColorFromHSV(hue: f32, saturation: f32, value: f32) -> Color;
  // pub fn ColorTint(color: Color, tint: Color) -> Color;
  // pub fn ColorBrightness(color: Color, factor: f32) -> Color;
  // pub fn ColorContrast(color: Color, contrast: f32) -> Color;
  // pub fn ColorAlpha(color: Color, alpha: f32) -> Color;
  // pub fn ColorAlphaBlend(dst: Color, src: Color, tint: Color) -> Color;
  // pub fn ColorLerp(color1: Color, color2: Color, factor: f32) -> Color;
  // pub fn GetColor(hexValue: u32) -> Color;
  pub fn GetPixelColor(
    src_ptr: *const std::ffi::c_void,
    format: crate::pixel_format::PixelFormat,
  ) -> crate::color::Color;
  pub fn SetPixelColor(
    dstPtr: *mut std::ffi::c_void,
    color: crate::color::Color,
    format: crate::pixel_format::PixelFormat,
  );
  pub fn GetPixelDataSize(width: i32, height: i32, format: crate::pixel_format::PixelFormat)
    -> i32;
}
