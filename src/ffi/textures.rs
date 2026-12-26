unsafe extern "C" {
  // Image loading functions
  pub fn LoadImage(file_name: *const std::ffi::c_char) -> super::Image;
  pub fn LoadImageRaw(
    file_name: *const std::ffi::c_char,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    format: crate::pixel_format::PixelFormat,
    header_size: std::ffi::c_int,
  ) -> super::Image;
  pub fn LoadImageAnim(
    file_name: *const std::ffi::c_char,
    frames: *mut std::ffi::c_int,
  ) -> super::Image;
  pub fn LoadImageAnimFromMemory(
    file_type: *const std::ffi::c_char,
    file_data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
    frames: *mut std::ffi::c_int,
  ) -> super::Image;
  pub fn LoadImageFromMemory(
    file_type: *const std::ffi::c_char,
    file_data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
  ) -> super::Image;
  pub fn LoadImageFromTexture(texture: super::Texture) -> super::Image;
  pub fn LoadImageFromScreen() -> super::Image;
  pub fn IsImageValid(image: super::Image) -> bool;
  pub fn UnloadImage(image: super::Image);
  pub fn ExportImage(image: super::Image, file_name: *const std::ffi::c_char) -> bool;
  // pub fn ExportImageToMemory(image: Image, file_type: *const i8, file_size: *mut i32) -> *mut u8;
  // pub fn ExportImageAsCode(image: Image, file_name: *const i8) -> bool;

  // Image generation functions
  pub fn GenImageColor(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    color: crate::color::Color,
  ) -> super::Image;
  pub fn GenImageGradientLinear(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    direction: std::ffi::c_int,
    start: crate::color::Color,
    end: crate::color::Color,
  ) -> super::Image;
  pub fn GenImageGradientRadial(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    density: std::ffi::c_float,
    inner: crate::color::Color,
    outer: crate::color::Color,
  ) -> super::Image;
  pub fn GenImageGradientSquare(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    density: std::ffi::c_float,
    inner: crate::color::Color,
    outer: crate::color::Color,
  ) -> super::Image;
  pub fn GenImageChecked(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    checks_x: std::ffi::c_int,
    checks_y: std::ffi::c_int,
    col_1: crate::color::Color,
    col_2: crate::color::Color,
  ) -> super::Image;
  pub fn GenImageWhiteNoise(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    factor: std::ffi::c_float,
  ) -> super::Image;
  pub fn GenImagePerlinNoise(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    offset_x: std::ffi::c_int,
    offset_y: std::ffi::c_int,
    scale: std::ffi::c_float,
  ) -> super::Image;
  pub fn GenImageCellular(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    tile_size: std::ffi::c_int,
  ) -> super::Image;
  pub fn GenImageText(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    text: *const std::ffi::c_char,
  ) -> super::Image;

  // Image manipulation functions
  pub fn ImageCopy(image: super::Image) -> super::Image;
  pub fn ImageFromImage(image: super::Image, rec: crate::rectangle::Rectangle) -> super::Image;
  pub fn ImageFromChannel(image: super::Image, selected_channel: std::ffi::c_int) -> super::Image;
  pub fn ImageText(
    text: *const std::ffi::c_char,
    font_size: std::ffi::c_int,
    color: crate::color::Color,
  ) -> super::Image;
  pub fn ImageTextEx(
    font: super::Font,
    text: *const std::ffi::c_char,
    font_size: std::ffi::c_float,
    spacing: std::ffi::c_float,
    tint: crate::color::Color,
  ) -> super::Image;
  pub fn ImageFormat(image: *mut super::Image, new_format: crate::pixel_format::PixelFormat);
  pub fn ImageToPOT(image: *mut super::Image, fill: crate::color::Color);
  pub fn ImageCrop(image: *mut super::Image, crop: crate::rectangle::Rectangle);
  pub fn ImageAlphaCrop(image: *mut super::Image, threshold: std::ffi::c_float);
  pub fn ImageAlphaClear(
    image: *mut super::Image,
    color: crate::color::Color,
    threshold: std::ffi::c_float,
  );
  pub fn ImageAlphaMask(image: *mut super::Image, alpha_mask: super::Image);
  pub fn ImageAlphaPremultiply(image: *mut super::Image);
  pub fn ImageBlurGaussian(image: *mut super::Image, blur_size: std::ffi::c_int);
  pub fn ImageKernelConvolution(
    image: *mut super::Image,
    kernel: *const std::ffi::c_float,
    kernel_size: std::ffi::c_int,
  );
  pub fn ImageResize(
    image: *mut super::Image,
    new_width: std::ffi::c_int,
    new_height: std::ffi::c_int,
  );
  pub fn ImageResizeNN(
    image: *mut super::Image,
    new_width: std::ffi::c_int,
    new_height: std::ffi::c_int,
  );
  pub fn ImageResizeCanvas(
    image: *mut super::Image,
    new_width: std::ffi::c_int,
    new_height: std::ffi::c_int,
    offset_x: std::ffi::c_int,
    offset_y: std::ffi::c_int,
    fill: crate::color::Color,
  );
  pub fn ImageMipmaps(image: *mut super::Image);
  pub fn ImageDither(
    image: *mut super::Image,
    r_bpp: std::ffi::c_int,
    g_bpp: std::ffi::c_int,
    b_bpp: std::ffi::c_int,
    a_bpp: std::ffi::c_int,
  );
  pub fn ImageFlipVertical(image: *mut super::Image);
  pub fn ImageFlipHorizontal(image: *mut super::Image);
  pub fn ImageRotate(image: *mut super::Image, degrees: std::ffi::c_int);
  pub fn ImageRotateCW(image: *mut super::Image);
  pub fn ImageRotateCCW(image: *mut super::Image);
  pub fn ImageColorTint(image: *mut super::Image, color: crate::color::Color);
  pub fn ImageColorInvert(image: *mut super::Image);
  pub fn ImageColorGrayscale(image: *mut super::Image);
  pub fn ImageColorContrast(image: *mut super::Image, contrast: std::ffi::c_int);
  pub fn ImageColorBrightness(image: *mut super::Image, brightness: std::ffi::c_int);
  pub fn ImageColorReplace(
    image: *mut super::Image,
    color: crate::color::Color,
    replace: crate::color::Color,
  );
  pub fn LoadImageColors(image: super::Image) -> *mut crate::color::Color;
  pub fn LoadImagePalette(
    image: super::Image,
    max_palette_size: std::ffi::c_int,
    color_count: *mut std::ffi::c_int,
  ) -> *mut crate::color::Color;
  pub fn UnloadImageColors(colors: *mut crate::color::Color);
  pub fn UnloadImagePalette(colors: *mut crate::color::Color);
  pub fn GetImageAlphaBorder(
    image: super::Image,
    threshold: std::ffi::c_float,
  ) -> crate::rectangle::Rectangle;
  pub fn GetImageColor(
    image: super::Image,
    x: std::ffi::c_int,
    y: std::ffi::c_int,
  ) -> crate::color::Color;

  // Image drawing functions
  pub fn ImageClearBackground(dst: *mut super::Image, color: crate::color::Color);
  pub fn ImageDrawPixel(
    dst: *mut super::Image,
    pos_x: std::ffi::c_int,
    pos_y: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn ImageDrawLine(
    dst: *mut super::Image,
    start_pos_x: std::ffi::c_int,
    start_pos_y: std::ffi::c_int,
    end_pos_x: std::ffi::c_int,
    end_pos_y: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn ImageDrawLineEx(
    dst: *mut super::Image,
    start: crate::vector2::Vector2,
    end: crate::vector2::Vector2,
    thick: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn ImageDrawTriangle(
    dst: *mut super::Image,
    v1: crate::vector2::Vector2,
    v2: crate::vector2::Vector2,
    v3: crate::vector2::Vector2,
    color: crate::color::Color,
  );
  pub fn ImageDrawTriangleGradient(
    dst: *mut super::Image,
    v1: crate::vector2::Vector2,
    v2: crate::vector2::Vector2,
    v3: crate::vector2::Vector2,
    c1: crate::color::Color,
    c2: crate::color::Color,
    c3: crate::color::Color,
  );
  pub fn ImageDrawRectangleRec(
    dst: *mut super::Image,
    rec: crate::rectangle::Rectangle,
    color: crate::color::Color,
  );
  pub fn ImageDrawRectanglePro(
    dst: *mut super::Image,
    rec: crate::rectangle::Rectangle,
    origin: crate::vector2::Vector2,
    rotation: std::ffi::c_float,
    color: crate::color::Color,
  );
  pub fn ImageDrawRectangleGradientEx(
    dst: *mut super::Image,
    rec: crate::rectangle::Rectangle,
    col1: crate::color::Color,
    col2: crate::color::Color,
    col3: crate::color::Color,
    col4: crate::color::Color,
  );
  pub fn ImageDrawCircle(
    dst: *mut super::Image,
    center_x: std::ffi::c_int,
    center_y: std::ffi::c_int,
    radius: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn ImageDrawCircleLines(
    dst: *mut super::Image,
    centerX: std::ffi::c_int,
    centerY: std::ffi::c_int,
    radius: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn ImageDrawCircleGradient(
    dst: *mut super::Image,
    center: crate::vector2::Vector2,
    radius: std::ffi::c_float,
    inner: crate::color::Color,
    outer: crate::color::Color,
  );

  pub fn ImageDrawImageEx(
    dst: *mut super::Image,
    src: super::Image,
    position: crate::vector2::Vector2,
    rotation: std::ffi::c_float,
    scale: std::ffi::c_float,
    tint: crate::color::Color,
  );
  pub fn ImageDrawImagePro(
    dst: *mut super::Image,
    src: super::Image,
    src_rec: crate::rectangle::Rectangle,
    dst_rec: crate::rectangle::Rectangle,
    origin: crate::vector2::Vector2,
    rotation: std::ffi::c_float,
    tint: crate::color::Color,
  );
  pub fn ImageDrawTextEx(
    dst: *mut super::Image,
    font: super::Font,
    text: *const std::ffi::c_char,
    position: crate::vector2::Vector2,
    font_size: std::ffi::c_float,
    spacing: std::ffi::c_float,
    tint: crate::color::Color,
  );
  pub fn ImageDrawTextPro(
    dst: *mut super::Image,
    font: super::Font,
    text: *const std::ffi::c_char,
    position: crate::vector2::Vector2,
    origin: crate::vector2::Vector2,
    rotation: std::ffi::c_float,
    font_size: std::ffi::c_float,
    spacing: std::ffi::c_float,
    tint: crate::color::Color,
  );

  // Texture loading functions
  // NOTE: These functions require GPU access
  pub fn LoadTexture(file_name: *const std::ffi::c_char) -> super::Texture;
  pub fn LoadTextureFromImage(image: super::Image) -> super::Texture;
  pub fn LoadTextureCubemap(
    image: super::Image,
    layout: crate::cubemap_layout::CubemapLayout,
  ) -> super::Texture;
  pub fn LoadRenderTextureEx(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    format: crate::pixel_format::PixelFormat,
  ) -> super::RenderTexture;
  pub fn IsTextureValid(texture: super::Texture) -> bool;
  pub fn UnloadTexture(texture: super::Texture);
  pub fn UnloadRenderTexture(target: super::RenderTexture);

  // Texture configuration functions
  pub fn GenTextureMipmaps(texture: *mut super::Texture);
  pub fn SetTextureFilter(texture: super::Texture, filter: crate::texture_filter::TextureFilter);
  pub fn SetTextureWrap(texture: super::Texture, wrap: crate::texture_wrap::TextureWrap);

  // Texture drawing functions
  pub fn DrawTexturePro(
    texture: super::Texture,
    source: crate::rectangle::Rectangle,
    dest: crate::rectangle::Rectangle,
    origin: crate::vector2::Vector2,
    rotation: std::ffi::c_float,
    tint: crate::color::Color,
  );
  pub fn DrawTextureNPatch(
    texture: super::Texture,
    n_patch_info: crate::n_patch_info::NPatchInfo,
    dest: crate::rectangle::Rectangle,
    origin: crate::vector2::Vector2,
    rotation: std::ffi::c_float,
    tint: crate::color::Color,
  );

  // Color/pixel related functions
  pub fn GetPixelColor(
    src_ptr: *const std::ffi::c_void,
    format: crate::pixel_format::PixelFormat,
  ) -> crate::color::Color;
  pub fn SetPixelColor(
    dstPtr: *mut std::ffi::c_void,
    color: crate::color::Color,
    format: crate::pixel_format::PixelFormat,
  );
  pub fn GetPixelDataSize(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    format: crate::pixel_format::PixelFormat,
  ) -> std::ffi::c_int;
}
