use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - logo raylib",
  );

  window.set_target_fps(60);

  while !window.should_close() {
    window.draw(|| {
      window.clear_background(RAYWHITE);

      Rectangle::new(
        SCREEN_WIDTH as f32 / 2.0 - 128.0,
        SCREEN_HEIGHT as f32 / 2.0 - 128.0,
        256.0,
        256.0,
      )
      .draw(BLACK);
      Rectangle::new(
        SCREEN_WIDTH as f32 / 2.0 - 112.0,
        SCREEN_HEIGHT as f32 / 2.0 - 112.0,
        224.0,
        224.0,
      )
      .draw(RAYWHITE);
      Text::new("raylib", 50).draw(SCREEN_WIDTH / 2 - 44, SCREEN_HEIGHT / 2 + 48, BLACK);

      Text::new("this is NOT a texture!", 10).draw(350, 370, GRAY);
    })
  }
}
