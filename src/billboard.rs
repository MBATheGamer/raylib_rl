/// Billboard struct
pub struct Billboard {
  texture: crate::texture::Texture,
  source: crate::rectangle::Rectangle,
  position: crate::vector3::Vector3,
  up: crate::vector3::Vector3,
  size: crate::vector2::Vector2,
  origin: crate::vector2::Vector2,
  rotation: f32,
}

impl Billboard {
  /// Billboard constructor
  pub fn new(
    texture: &crate::texture::Texture,
    position: crate::vector3::Vector3,
    scale: f32,
  ) -> Billboard {
    let source =
      crate::rectangle::Rectangle::new(0.0, 0.0, texture.width() as f32, texture.height() as f32);

    let up = crate::vector3::Vector3::new(0.0, 1.0, 0.0);

    let size = crate::vector2::Vector2::new(scale * (source.width / source.height).abs(), scale);

    return Billboard {
      texture: crate::texture::Texture { raw: texture.raw },
      source,
      position,
      up,
      size,
      origin: size * 0.5,
      rotation: 0.0,
    };
  }

  /// Get billboard texture value
  pub fn texture(&self) -> &crate::texture::Texture {
    return &self.texture;
  }

  /// Get billboard source value
  pub fn source(&self) -> crate::rectangle::Rectangle {
    return self.source;
  }

  /// Get billboard position value
  pub fn position(&self) -> crate::vector3::Vector3 {
    return self.position;
  }

  /// Get billboard up value
  pub fn up(&self) -> crate::vector3::Vector3 {
    return self.up;
  }

  /// Get billboard size value
  pub fn size(&self) -> crate::vector2::Vector2 {
    return self.size;
  }

  /// Get billboard origin value
  pub fn origin(&self) -> crate::vector2::Vector2 {
    return self.origin;
  }

  /// Get billboard rotation value
  pub fn rotation(&self) -> f32 {
    return self.rotation;
  }

  /// Set billboard texture value
  pub fn set_texture(&mut self, texture: crate::texture::Texture) {
    self.texture = texture;
  }

  /// Set billboard source value
  pub fn set_source(&mut self, source: crate::rectangle::Rectangle) {
    self.source = source;
  }

  /// Set billboard position value
  pub fn set_position(&mut self, position: crate::vector3::Vector3) {
    self.position = position;
  }

  /// Set billboard up value
  pub fn set_up(&mut self, up: crate::vector3::Vector3) {
    self.up = up;
  }

  /// Set billboard size value
  pub fn set_size(&mut self, size: crate::vector2::Vector2) {
    self.size = size;
  }

  /// Set billboard origin value
  pub fn set_origin(&mut self, origin: crate::vector2::Vector2) {
    self.origin = origin;
  }

  /// Set billboard rotation value
  pub fn set_rotation(&mut self, rotation: f32) {
    self.rotation = rotation;
  }

  /// Draw a billboard texture
  pub fn draw(&self, camera: &crate::camera_3d::Camera3D, tint: crate::color::Color) {
    unsafe {
      crate::ffi::DrawBillboardPro(
        *camera,
        self.texture.raw,
        self.source,
        self.position,
        self.up,
        self.size,
        self.origin,
        self.rotation,
        tint,
      )
    };
  }
}
