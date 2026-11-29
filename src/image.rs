#[derive(Clone)]
/// Image struct
pub struct Image {
  pub(crate) raw: crate::ffi::Image,
}

/// NOTE: These functions do not require GPU access
impl Image {
  /// Image constructor
  pub fn new<T>(
    data: &[T],
    width: i32,
    height: i32,
    mipmaps: i32,
    format: crate::pixel_format::PixelFormat,
  ) -> Image {
    return Self {
      raw: crate::ffi::Image {
        data: data.as_ptr() as *mut std::ffi::c_void,
        width,
        height,
        mipmaps,
        format,
      },
    };
  }

  /// Load image from file into CPU memory (RAM)
  pub fn load(file_name: &str) -> Image {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { super::ffi::LoadImage(file_name.as_ptr()) };

    return Self { raw };
  }

  /// Load image from RAW file data
  pub fn load_raw(
    file_name: &str,
    width: i32,
    height: i32,
    format: crate::pixel_format::PixelFormat,
    header_size: i32,
  ) -> Image {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let raw =
      unsafe { super::ffi::LoadImageRaw(file_name.as_ptr(), width, height, format, header_size) };

    return Self { raw };
  }

  /// Load image sequence from file (frames appended to image.data)
  pub fn load_anim(file_name: &str) -> (Image, i32) {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let mut frames = 0;

    let raw = unsafe { crate::ffi::LoadImageAnim(file_name.as_ptr(), &mut frames) };
    let image = Self { raw };

    return (image, frames);
  }

  /// Load image sequence from memory buffer
  pub fn load_anim_from_memory(
    file_type: &str,
    file_data: *const u8,
    data_size: i32,
  ) -> (Image, i32) {
    let file_type = std::ffi::CString::new(file_type).expect("[ERROR] Expecting a valid string");

    let mut frames = 0;

    let raw = unsafe {
      crate::ffi::LoadImageAnimFromMemory(file_type.as_ptr(), file_data, data_size, &mut frames)
    };

    return (Image { raw }, frames);
  }

  /// Load image from memory buffer, fileType refers to extension: i.e. '.png'
  pub fn load_from_memory(file_type: &str, file_data: *const u8, data_size: i32) -> Image {
    let file_type = std::ffi::CString::new(file_type).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::LoadImageFromMemory(file_type.as_ptr(), file_data, data_size) };

    return Image { raw };
  }

  /// Load image from screen buffer (screenshot)
  pub fn load_from_screen() -> Image {
    let raw = unsafe { crate::ffi::LoadImageFromScreen() };

    return Image { raw };
  }

  /// Load texture from image data
  pub fn to_texture(&self) -> crate::texture::Texture {
    let raw = unsafe { crate::ffi::LoadTextureFromImage(self.raw) };

    return crate::texture::Texture { raw };
  }

  /// Load cubemap from image, multiple image cubemap layouts supported
  pub fn to_texture_cubemap(
    &self,
    layout: crate::cubemap_layout::CubemapLayout,
  ) -> crate::texture::Texture {
    let raw = unsafe { crate::ffi::LoadTextureCubemap(self.raw, layout) };

    return crate::texture::Texture { raw };
  }

  /// Check if an image is valid (data and parameters)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsImageValid(self.raw) };
  }

  /// Export image data to file, returns true on success
  pub fn export(&self, file_name: &str) -> bool {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::ExportImage(self.raw, file_name.as_ptr()) };
  }

  /// Generate image: plain color
  pub fn gen_color(width: i32, height: i32, color: crate::color::Color) -> Image {
    let raw = unsafe { super::ffi::GenImageColor(width, height, color) };

    return Self { raw };
  }

  /// Generate image: linear gradient, direction in degrees [0..360], 0=Vertical gradient
  pub fn gen_gradient_linear(
    width: i32,
    height: i32,
    direction: i32,
    start: crate::color::Color,
    end: crate::color::Color,
  ) -> Image {
    let raw = unsafe { super::ffi::GenImageGradientLinear(width, height, direction, start, end) };

    return Self { raw };
  }

  /// Generate image: radial gradient
  pub fn gen_gradient_radial(
    width: i32,
    height: i32,
    density: f32,
    inner: crate::color::Color,
    outer: crate::color::Color,
  ) -> Image {
    let raw = unsafe { super::ffi::GenImageGradientRadial(width, height, density, inner, outer) };

    return Self { raw };
  }

  /// Generate image: square gradient
  pub fn gen_gradient_square(
    width: i32,
    height: i32,
    density: f32,
    inner: crate::color::Color,
    outer: crate::color::Color,
  ) -> Image {
    let raw = unsafe { super::ffi::GenImageGradientSquare(width, height, density, inner, outer) };

    return Self { raw };
  }

  /// Generate image: checked
  pub fn gen_checked(
    width: i32,
    height: i32,
    checks_x: i32,
    checks_y: i32,
    col_1: crate::color::Color,
    col_2: crate::color::Color,
  ) -> Image {
    let raw =
      unsafe { super::ffi::GenImageChecked(width, height, checks_x, checks_y, col_1, col_2) };

    return Self { raw };
  }

  /// Generate image: white noise
  pub fn gen_white_noise(width: i32, height: i32, factor: f32) -> Image {
    let raw = unsafe { super::ffi::GenImageWhiteNoise(width, height, factor) };

    return Self { raw };
  }

  /// Generate image: perlin noise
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

  /// Generate image: cellular algorithm, bigger tileSize means bigger cells
  pub fn gen_cellular(width: i32, height: i32, tile_size: i32) -> Image {
    let raw = unsafe { super::ffi::GenImageCellular(width, height, tile_size) };

    return Self { raw };
  }

  /// Generate image: grayscale image from text data
  pub fn gen_text(width: i32, height: i32, text: &str) -> Image {
    let text = std::ffi::CString::new(text).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::GenImageText(width, height, text.as_ptr()) };

    return Image { raw };
  }

  /// Create an image duplicate (useful for transformations)
  pub fn copy(&self) -> Image {
    let raw = unsafe { crate::ffi::ImageCopy(self.raw) };

    return Image { raw };
  }

  /// Create an image from another image piece
  pub fn from_image(&self, rec: crate::rectangle::Rectangle) -> Image {
    let raw = unsafe { crate::ffi::ImageFromImage(self.raw, rec) };

    return Image { raw };
  }

  /// Create an image from text (default font)
  pub fn text(text: &str, font_size: i32, color: crate::color::Color) -> Image {
    let text = std::ffi::CString::new(text).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::ImageText(text.as_ptr(), font_size, color) };

    return Image { raw };
  }

  /// Create an image from text (custom sprite font)
  pub fn text_ex(
    font: crate::font::Font,
    text: &str,
    font_size: f32,
    spacing: f32,
    tint: crate::color::Color,
  ) -> Image {
    let text = std::ffi::CString::new(text).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::ImageTextEx(font.raw, text.as_ptr(), font_size, spacing, tint) };

    return Image { raw };
  }

  /// Create an image from a selected channel of another image (GRAYSCALE)
  pub fn channel(&self, selected_channel: i32) -> Image {
    let raw = unsafe { crate::ffi::ImageFromChannel(self.raw, selected_channel) };

    return Self { raw };
  }

  /// Convert image data to desired format
  pub fn format(&mut self, new_format: crate::pixel_format::PixelFormat) {
    unsafe { crate::ffi::ImageFormat(&mut self.raw, new_format) };
  }

  /// Convert image to POT (power-of-two)
  pub fn to_pot(&mut self, fill: crate::color::Color) {
    unsafe { crate::ffi::ImageToPOT(&mut self.raw, fill) };
  }

  /// Crop an image to a defined rectangle
  pub fn crop(&mut self, crop: crate::rectangle::Rectangle) {
    unsafe { super::ffi::ImageCrop(&mut self.raw, crop) };
  }

  /// Crop image depending on alpha value
  pub fn alpha_crop(&mut self, threshold: f32) {
    unsafe { crate::ffi::ImageAlphaCrop(&mut self.raw, threshold) };
  }

  /// Clear alpha channel to desired color
  pub fn alpha_clear(&mut self, color: crate::color::Color, threshold: f32) {
    unsafe { crate::ffi::ImageAlphaClear(&mut self.raw, color, threshold) };
  }

  /// Apply alpha mask to image
  pub fn alpha_mask(&mut self, alpha_mask: &Image) {
    unsafe { crate::ffi::ImageAlphaMask(&mut self.raw, alpha_mask.raw) };
  }

  /// Premultiply alpha channel
  pub fn alpha_premultiply(&mut self) {
    unsafe { crate::ffi::ImageAlphaPremultiply(&mut self.raw) };
  }

  /// Apply Gaussian blur using a box blur approximation
  pub fn blur_gaussian(&mut self, blur_size: i32) {
    unsafe { crate::ffi::ImageBlurGaussian(&mut self.raw, blur_size) };
  }

  /// Apply custom square convolution kernel to image
  pub fn kernel_convolution(&mut self, kernel: &[f32]) {
    unsafe {
      crate::ffi::ImageKernelConvolution(&mut self.raw, kernel.as_ptr(), kernel.len() as i32)
    };
  }

  /// Resize image (Bicubic scaling algorithm)
  pub fn resize(&mut self, new_width: i32, new_height: i32) {
    unsafe { super::ffi::ImageResize(&mut self.raw, new_width, new_height) };
  }

  /// Resize image (Nearest-Neighbor scaling algorithm)
  pub fn resize_nn(&mut self, new_width: i32, new_height: i32) {
    unsafe { crate::ffi::ImageResizeNN(&mut self.raw, new_width, new_height) };
  }

  /// Resize canvas and fill with color
  pub fn resize_canvas(
    &mut self,
    new_width: i32,
    new_height: i32,
    offset_x: i32,
    offset_y: i32,
    fill: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageResizeCanvas(
        &mut self.raw,
        new_width,
        new_height,
        offset_x,
        offset_y,
        fill,
      )
    };
  }

  /// Compute all mipmap levels for a provided image
  pub fn mipmaps(&mut self) {
    unsafe { crate::ffi::ImageMipmaps(&mut self.raw) };
  }

  /// Dither image data to 16bpp or lower (Floyd-Steinberg dithering)
  pub fn dither(&mut self, r_bpp: i32, g_bpp: i32, b_bpp: i32, a_bpp: i32) {
    unsafe { crate::ffi::ImageDither(&mut self.raw, r_bpp, g_bpp, b_bpp, a_bpp) };
  }

  /// Flip image vertically
  pub fn flip_vertical(&mut self) {
    unsafe { super::ffi::ImageFlipVertical(&mut self.raw) };
  }

  /// Flip image horizontally
  pub fn flip_horizontal(&mut self) {
    unsafe { super::ffi::ImageFlipHorizontal(&mut self.raw) };
  }

  /// Rotate image by input angle in degrees (-359 to 359)
  pub fn rotate(&mut self, degrees: i32) {
    unsafe { crate::ffi::ImageRotate(&mut self.raw, degrees) };
  }

  /// Rotate image clockwise 90deg
  pub fn rotate_cw(&mut self) {
    unsafe { crate::ffi::ImageRotateCW(&mut self.raw) };
  }

  /// Rotate image counter-clockwise 90deg
  pub fn rotate_ccw(&mut self) {
    unsafe { crate::ffi::ImageRotateCCW(&mut self.raw) };
  }

  /// Modify image color: tint
  pub fn color_tint(&mut self, color: crate::color::Color) {
    unsafe { crate::ffi::ImageColorTint(&mut self.raw, color) };
  }

  /// Modify image color: invert
  pub fn color_invert(&mut self) {
    unsafe { crate::ffi::ImageColorInvert(&mut self.raw) };
  }

  /// Modify image color: grayscale
  pub fn color_grayscale(&mut self) {
    unsafe { crate::ffi::ImageColorGrayscale(&mut self.raw) };
  }

  /// Modify image color: contrast (-100 to 100)
  pub fn color_contrast(&mut self, contrast: i32) {
    unsafe { crate::ffi::ImageColorContrast(&mut self.raw, contrast) };
  }

  /// Modify image color: brightness (-255 to 255)
  pub fn color_brightness(&mut self, brightness: i32) {
    unsafe { crate::ffi::ImageColorBrightness(&mut self.raw, brightness) };
  }

  /// Modify image color: replace color
  pub fn color_replace(&mut self, color: crate::color::Color, replace: crate::color::Color) {
    unsafe { crate::ffi::ImageColorReplace(&mut self.raw, color, replace) };
  }

  /// Load color data from image as a Color array (RGBA - 32bit)
  pub fn to_colors(&self) -> Vec<crate::color::Color> {
    let ptr = unsafe { crate::ffi::LoadImageColors(self.raw) };

    return unsafe {
      Vec::from_raw_parts(
        ptr,
        (self.raw.width * self.raw.height) as usize,
        (self.raw.width * self.raw.height) as usize,
      )
    };
  }

  /// Load colors palette from image as a Color array (RGBA - 32bit)
  pub fn to_color_palette(&self, max_palette_size: i32) -> Vec<crate::color::Color> {
    let mut color_count = 0;

    let ptr = unsafe { crate::ffi::LoadImagePalette(self.raw, max_palette_size, &mut color_count) };

    return unsafe { Vec::from_raw_parts(ptr, color_count as usize, color_count as usize) };
  }

  /// Get image alpha border rectangle
  pub fn alpha_border(&self, threshold: f32) -> crate::rectangle::Rectangle {
    return unsafe { crate::ffi::GetImageAlphaBorder(self.raw, threshold) };
  }

  /// Get image pixel color at (x, y) position
  pub fn color(&self, x: i32, y: i32) -> crate::color::Color {
    return unsafe { crate::ffi::GetImageColor(self.raw, x, y) };
  }

  /// Clear image background with provided color
  pub fn clear_background(&mut self, color: crate::color::Color) {
    unsafe { crate::ffi::ImageClearBackground(&mut self.raw, color) };
  }

  /// Draw pixel within an image
  pub fn draw_pixel(&mut self, pos_x: i32, pos_y: i32, color: crate::color::Color) {
    unsafe { crate::ffi::ImageDrawPixel(&mut self.raw, pos_x, pos_y, color) };
  }

  /// Draw line within an image
  pub fn draw_line(
    &mut self,
    start_pos_x: i32,
    start_pos_y: i32,
    end_pos_x: i32,
    end_pos_y: i32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawLine(
        &mut self.raw,
        start_pos_x,
        start_pos_y,
        end_pos_x,
        end_pos_y,
        color,
      )
    };
  }

  /// Draw a line defining thickness within an image
  pub fn draw_line_ex(
    &mut self,
    start: crate::vector2::Vector2,
    end: crate::vector2::Vector2,
    thick: i32,
    color: crate::color::Color,
  ) {
    unsafe { crate::ffi::ImageDrawLineEx(&mut self.raw, start, end, thick, color) };
  }

  /// Draw a lines sequence within an image
  pub fn draw_line_strip(
    &mut self,
    points: &[crate::vector2::Vector2],
    color: crate::color::Color,
  ) {
    for i in 0..points.len() - 1 {
      unsafe {
        crate::ffi::ImageDrawLine(
          &mut self.raw,
          points[i].x as i32,
          points[i].y as i32,
          points[i + 1].x as i32,
          points[i + 1].y as i32,
          color,
        )
      };
    }
  }

  /// Draw triangle within an image
  pub fn draw_triangle(
    &mut self,
    v1: crate::vector2::Vector2,
    v2: crate::vector2::Vector2,
    v3: crate::vector2::Vector2,
    color: crate::color::Color,
  ) {
    unsafe { crate::ffi::ImageDrawTriangle(&mut self.raw, v1, v2, v3, color) };
  }

  /// Draw triangle with interpolated colors within an image
  pub fn draw_triangle_gradient(
    &mut self,
    v1: crate::vector2::Vector2,
    v2: crate::vector2::Vector2,
    v3: crate::vector2::Vector2,
    c1: crate::color::Color,
    c2: crate::color::Color,
    c3: crate::color::Color,
  ) {
    unsafe { crate::ffi::ImageDrawTriangleGradient(&mut self.raw, v1, v2, v3, c1, c2, c3) };
  }

  /// Draw triangle outline within an image
  pub fn draw_triangle_lines(
    &mut self,
    v1: crate::vector2::Vector2,
    v2: crate::vector2::Vector2,
    v3: crate::vector2::Vector2,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawLine(
        &mut self.raw,
        v1.x as i32,
        v1.y as i32,
        v2.x as i32,
        v2.y as i32,
        color,
      )
    };
    unsafe {
      crate::ffi::ImageDrawLine(
        &mut self.raw,
        v2.x as i32,
        v2.y as i32,
        v3.x as i32,
        v3.y as i32,
        color,
      )
    };
    unsafe {
      crate::ffi::ImageDrawLine(
        &mut self.raw,
        v3.x as i32,
        v3.y as i32,
        v1.x as i32,
        v1.y as i32,
        color,
      )
    };
  }

  /// Draw a triangle fan defined by points within an image (first vertex is the center)
  pub fn draw_triangle_fan(
    &mut self,
    points: &[crate::vector2::Vector2],
    color: crate::color::Color,
  ) {
    if points.len() >= 3 {
      for i in 1..points.len() - 1 {
        unsafe {
          crate::ffi::ImageDrawTriangle(&mut self.raw, points[0], points[i], points[i + 1], color)
        };
      }
    }
  }

  /// Draw a triangle strip defined by points within an image
  pub fn draw_triangle_strip(
    &mut self,
    points: &[crate::vector2::Vector2],
    color: crate::color::Color,
  ) {
    if points.len() >= 3 {
      for i in 2..points.len() {
        if i % 2 == 0 {
          unsafe {
            crate::ffi::ImageDrawTriangle(
              &mut self.raw,
              points[i],
              points[i - 2],
              points[i - 1],
              color,
            )
          };
        } else {
          unsafe {
            crate::ffi::ImageDrawTriangle(
              &mut self.raw,
              points[i],
              points[i - 1],
              points[i - 2],
              color,
            )
          };
        }
      }
    }
  }

  /// Draw rectangle within an image
  pub fn draw_rectangle(
    &mut self,
    rectangle: crate::rectangle::Rectangle,
    color: crate::color::Color,
  ) {
    unsafe { crate::ffi::ImageDrawRectangleRec(&mut self.raw, rectangle, color) };
  }

  /// Draw a color-filled rectangle with pro parameters within and image
  pub fn draw_rectangle_pro(
    &mut self,
    rec: crate::rectangle::Rectangle,
    origin: crate::vector2::Vector2,
    rotation: f32,
    color: crate::color::Color,
  ) {
    unsafe { crate::ffi::ImageDrawRectanglePro(&mut self.raw, rec, origin, rotation, color) };
  }

  /// Draw rectangle lines within an image
  pub fn draw_rectangle_lines(
    &mut self,
    rec: crate::rectangle::Rectangle,
    color: crate::color::Color,
  ) {
    self.draw_rectangle_lines_ex(rec, 1.0, color);
  }

  /// Draw rectangle lines within an image with line thickness
  pub fn draw_rectangle_lines_ex(
    &mut self,
    rec: crate::rectangle::Rectangle,
    thick: f32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawRectangleRec(
        &mut self.raw,
        crate::rectangle::Rectangle {
          x: rec.x,
          y: rec.y,
          width: rec.width,
          height: thick,
        },
        color,
      )
    };
    unsafe {
      crate::ffi::ImageDrawRectangleRec(
        &mut self.raw,
        crate::rectangle::Rectangle {
          x: rec.x,
          y: rec.y + thick,
          width: thick,
          height: rec.height - thick * 2.0,
        },
        color,
      )
    };
    unsafe {
      crate::ffi::ImageDrawRectangleRec(
        &mut self.raw,
        crate::rectangle::Rectangle {
          x: rec.x + rec.width - thick,
          y: rec.y + thick,
          width: thick,
          height: rec.height - thick * 2.0,
        },
        color,
      )
    };
    unsafe {
      crate::ffi::ImageDrawRectangleRec(
        &mut self.raw,
        crate::rectangle::Rectangle {
          x: rec.x,
          y: rec.y + rec.height - thick,
          width: rec.width,
          height: thick,
        },
        color,
      )
    };
  }

  /// Draw rectangle with gradient colors within an image, counter-clockwise color order
  pub fn draw_rectangle_gradient_ex(
    &mut self,
    rec: crate::rectangle::Rectangle,
    col1: crate::color::Color,
    col2: crate::color::Color,
    col3: crate::color::Color,
    col4: crate::color::Color,
  ) {
    unsafe { crate::ffi::ImageDrawRectangleGradientEx(&mut self.raw, rec, col1, col2, col3, col4) };
  }

  /// Draw a filled circle within an image
  pub fn draw_circle(&mut self, circle: crate::circle::Circle, color: crate::color::Color) {
    unsafe {
      crate::ffi::ImageDrawCircle(
        &mut self.raw,
        circle.center.x as i32,
        circle.center.y as i32,
        circle.radius as i32,
        color,
      )
    };
  }

  /// Draw circle outline within an image
  pub fn draw_circle_border(
    &mut self,
    center: crate::vector2::Vector2,
    radius: i32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawCircleLines(
        &mut self.raw,
        center.x as i32,
        center.y as i32,
        radius,
        color,
      )
    };
  }

  /// Draw a gradient-filled circle within an image
  pub fn draw_circle_gradient(
    &mut self,
    center: crate::vector2::Vector2,
    radius: f32,
    inner: crate::color::Color,
    outer: crate::color::Color,
  ) {
    unsafe { crate::ffi::ImageDrawCircleGradient(&mut self.raw, center, radius, inner, outer) };
  }

  /// Draw an image within an image
  pub fn draw_image(&mut self, src: Image, pos_x: f32, pos_y: f32, tint: crate::color::Color) {
    let src_rec = crate::rectangle::Rectangle {
      x: 0.0,
      y: 0.0,
      width: src.width as f32,
      height: src.height as f32,
    };

    let dst_rec = crate::rectangle::Rectangle {
      x: pos_x,
      y: pos_y,
      width: src_rec.width,
      height: src_rec.height,
    };

    unsafe {
      crate::ffi::ImageDrawImagePro(
        &mut self.raw,
        src.raw,
        src_rec,
        dst_rec,
        crate::vector2::Vector2 { x: 0.0, y: 0.0 },
        0.0,
        tint,
      )
    };
  }

  /// Draw an image with scaling and rotation within an image
  pub fn draw_image_ex(
    &mut self,
    src: Image,
    position: crate::vector2::Vector2,
    rotation: f32,
    scale: f32,
    tint: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawImageEx(&mut self.raw, src.raw, position, rotation, scale, tint)
    };
  }

  /// Draw a part of an image defined by a rectangle within an image
  pub fn draw_image_rec(
    &mut self,
    src: Image,
    src_rec: crate::rectangle::Rectangle,
    position: crate::vector2::Vector2,
    tint: crate::color::Color,
  ) {
    let dst_rec = crate::rectangle::Rectangle {
      x: position.x,
      y: position.y,
      width: src_rec.width,
      height: src_rec.height,
    };

    unsafe {
      crate::ffi::ImageDrawImagePro(
        &mut self.raw,
        src.raw,
        src_rec,
        dst_rec,
        crate::vector2::Vector2 { x: 0.0, y: 0.0 },
        0.0,
        tint,
      )
    };
  }

  /// Draw a part of an image defined by a rectangle into destination rectangle, with scaling and rotation, within an image
  pub fn draw_image_pro(
    &mut self,
    src: Image,
    src_rec: crate::rectangle::Rectangle,
    dst_rec: crate::rectangle::Rectangle,
    origin: crate::vector2::Vector2,
    rotation: f32,
    tint: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawImagePro(
        &mut self.raw,
        src.raw,
        src_rec,
        dst_rec,
        origin,
        rotation,
        tint,
      )
    };
  }

  /// Draw text (using default font) within an image (destination)
  pub fn draw_text(
    &mut self,
    text: &str,
    pos_x: f32,
    pos_y: f32,
    font_size: f32,
    color: crate::color::Color,
  ) {
    let text = std::ffi::CString::new(text).expect("[ERROR] Expecting a valid string");

    unsafe {
      crate::ffi::ImageDrawTextEx(
        &mut self.raw,
        crate::ffi::GetFontDefault(),
        text.as_ptr(),
        crate::vector2::Vector2 { x: pos_x, y: pos_y },
        font_size,
        1.0,
        color,
      )
    };
  }

  /// Draw text (custom sprite font) within an image (destination)
  pub fn draw_text_ex(
    &mut self,
    font: crate::font::Font,
    text: &str,
    position: crate::vector2::Vector2,
    font_size: f32,
    spacing: f32,
    tint: crate::color::Color,
  ) {
    let text = std::ffi::CString::new(text).expect("[ERROR] Expecting a valid string");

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
    };
  }

  /// Draw text using and: Font pro parameters (rotation)
  pub fn draw_text_pro(
    &mut self,
    font: crate::font::Font,
    text: &str,
    position: crate::vector2::Vector2,
    origin: crate::vector2::Vector2,
    rotation: f32,
    font_size: f32,
    spacing: f32,
    tint: crate::color::Color,
  ) {
    let text = std::ffi::CString::new(text).expect("[ERROR] Expecting a valid string");

    unsafe {
      crate::ffi::ImageDrawTextPro(
        &mut self.raw,
        font.raw,
        text.as_ptr(),
        position,
        origin,
        rotation,
        font_size,
        spacing,
        tint,
      )
    };
  }
}

impl Drop for Image {
  /// Unload image from CPU memory (RAM)
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadImage(self.raw) };
  }
}

impl std::ops::Deref for Image {
  type Target = crate::ffi::Image;

  fn deref(&self) -> &crate::ffi::Image {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Image {
  fn deref_mut(&mut self) -> &mut crate::ffi::Image {
    return &mut self.raw;
  }
}
