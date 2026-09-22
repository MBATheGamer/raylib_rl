use raylib_rl::prelude::*;

fn main() {
  let platform = env!("PLATFORM");
  let glsl_version = if platform == "DESKTOP" { 330 } else { 100 };

  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [text] example - font sdf",
  );

  let msg = "Signed Distance Fields";

  let file_data = File::load_data("resources/anonymous_pro_bold.ttf");

  let mut font_default = Font::new(16, 95);
  let glyphs = Font::load_data(
    &file_data,
    16,
    &[],
    95,
    FontType::Default,
    &mut font_default.glyph_count,
  );

  font_default.set_glyphs(glyphs);

  let mut atlas = font_default.gen_image_atlas(4, 0);
  font_default.set_texture(Texture::load_from_image(atlas));

  let mut font_sdf = Font::new(16, 95);
  let glyphs = Font::load_data(
    &file_data,
    16,
    &[],
    0,
    FontType::SDF,
    &mut font_sdf.glyph_count,
  );

  font_sdf.set_glyphs(glyphs);

  atlas = font_sdf.gen_image_atlas(0, 1);
  font_sdf.set_texture(Texture::load_from_image(atlas));

  let shader = Shader::load(
    "",
    &format!("resources/shaders/glsl{}/sdf.fs", glsl_version),
  );
  font_sdf.texture().set_filter(TextureFilter::Bilinear);

  let mut font_position = Vector2::new(40.0, SCREEN_HEIGHT as f32 / 2.0 - 50.0);
  let mut font_size = 16.0;

  window.set_target_fps(60);

  while !window.should_close() {
    font_size += Mouse::get_wheel_move() * 8.0;

    if font_size < 6.0 {
      font_size = 6.0;
    }

    let current_font = if KeyboardKey::Space.is_down() { 1 } else { 0 };

    let text_size = if current_font == 0 {
      Text::new(msg, font_size as i32).measure_ex(font_default.clone(), 0.0)
    } else {
      Text::new(msg, font_size as i32).measure_ex(font_sdf.clone(), 0.0)
    };

    font_position.x = window.get_screen_width() as f32 / 2.0 - text_size.x / 2.0;
    font_position.y = window.get_screen_height() as f32 / 2.0 - text_size.y / 2.0 + 80.0;

    window.draw(|| {
      window.clear_background(RAYWHITE);

      if current_font == 1 {
        shader.shader_mode(|| {
          Text::new(msg, font_size as i32).draw_ex(&font_sdf, font_position, 0.0, BLACK);
        });

        font_sdf.texture().draw(10, 10, BLACK);
      } else {
        Text::new(msg, font_size as i32).draw_ex(&font_default, font_position, 0.0, BLACK);
        font_default.texture().draw(10, 10, BLACK);
      }

      if current_font == 1 {
        Text::new("SDF!", 80).draw(320, 20, RED);
      } else {
        Text::new("default font", 30).draw(315, 40, GRAY);
      }

      Text::new("FONT SIZE: 16.0", 20).draw(window.get_screen_width() - 240, 20, DARKGRAY);
      Text::new(&format!("RENDER SIZE: {:02.02}", font_size), 20).draw(
        window.get_screen_width() - 240,
        50,
        DARKGRAY,
      );
      Text::new("Use MOUSE WHEEL to SCALE TEXT!", 10).draw(
        window.get_screen_width() - 240,
        90,
        DARKGRAY,
      );

      Text::new("HOLD SPACE to USE SDF FONT VERSION!", 20).draw(
        340,
        window.get_screen_height() - 30,
        MAROON,
      );
    });
  }
}
