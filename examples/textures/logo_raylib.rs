use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - logo raylib",
  );

  let texture = Texture::load("resources/raylib_logo.png");

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      window.clear_background(RAYWHITE);

      texture.draw(
        SCREEN_WIDTH / 2 - texture.width() / 2,
        SCREEN_HEIGHT / 2 - texture.height() / 2,
        WHITE,
      );

      Text::new("this IS a texture!", 10).draw(360, 370, GRAY);
    });
  }
}
