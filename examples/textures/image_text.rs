use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - image text",
  );

  let mut parrots = Image::load("resources/parrots.png");

  let font = Font::load_ex("resources/KAISG.ttf", 64, &[], 0);

  parrots.draw_text_ex(
    font.clone(),
    "[Parrots font drawing]",
    Vector2::new(20.0, 20.0),
    font.base_size as f32,
    0.0,
    RED,
  );

  let texture = Texture::load_from_image(parrots);
  // UnloadImage(parrots);

  let position = Vector2::new(
    SCREEN_WIDTH as f32 / 2.0 - texture.width() as f32 / 2.0,
    SCREEN_HEIGHT as f32 / 2.0 - texture.height() as f32 / 2.0 - 20.0,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    let show_font = KeyboardKey::Space.is_down();

    window.draw(|| {
      window.clear_background(RAYWHITE);

      if !show_font {
        texture.draw(position.x as i32, position.y as i32, WHITE);

        Text::new("[Parrots font drawing]", font.base_size).draw_ex(
          &font,
          Vector2::new(position.x + 20.0, position.y + 20.0 + 280.0),
          0.0,
          WHITE,
        );
      } else {
        font
          .texture()
          .draw(SCREEN_WIDTH / 2 - font.texture().width() / 2, 50, BLACK);
      }

      Text::new("PRESS SPACE to SHOW FONT ATLAS USED", 10).draw(290, 420, DARKGRAY);
    });
  }
}
