use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - background scrolling",
  );

  let background = Texture::load("resources/cyberpunk_street_background.png");
  let midground = Texture::load("resources/cyberpunk_street_midground.png");
  let foreground = Texture::load("resources/cyberpunk_street_foreground.png");

  let mut scrolling_back = 0.0;
  let mut scrolling_mid = 0.0;
  let mut scrolling_fore = 0.0;

  window.set_target_fps(60);

  while !window.should_close() {
    scrolling_back -= 0.1;
    scrolling_mid -= 0.5;
    scrolling_fore -= 1.0;

    if scrolling_back as i32 <= -background.width() * 2 {
      scrolling_back = 0.0;
    }
    if scrolling_mid as i32 <= -midground.width() * 2 {
      scrolling_mid = 0.0;
    }
    if scrolling_fore as i32 <= -foreground.width() * 2 {
      scrolling_fore = 0.0;
    }

    window.draw(|| {
      window.clear_background(Color::get(0x052c46ff));

      background.draw_ex(Vector2::new(scrolling_back, 20.0), 0.0, 2.0, WHITE);

      background.draw_ex(
        Vector2::new(background.width() as f32 * 2.0 + scrolling_back, 20.0),
        0.0,
        2.0,
        WHITE,
      );

      midground.draw_ex(Vector2::new(scrolling_mid, 20.0), 0.0, 2.0, WHITE);

      midground.draw_ex(
        Vector2::new(midground.width() as f32 * 2.0 + scrolling_mid, 20.0),
        0.0,
        2.0,
        WHITE,
      );

      foreground.draw_ex(Vector2::new(scrolling_fore, 70.0), 0.0, 2.0, WHITE);

      foreground.draw_ex(
        Vector2::new(foreground.width() as f32 * 2.0 + scrolling_fore, 70.0),
        0.0,
        2.0,
        WHITE,
      );

      Text::new("BACKGROUND SCROLLING & PARALLAX", 20).draw(10, 10, RED);
      Text::new(
        "(c) Cyberpunk Street Environment by Luis Zuno (@ansimuz)",
        10,
      )
      .draw(SCREEN_WIDTH - 330, SCREEN_HEIGHT - 20, RAYWHITE);
    });
  }
}
