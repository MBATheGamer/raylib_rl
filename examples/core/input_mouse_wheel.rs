use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input mouse wheel",
  );

  let mut small_box = Rectangle::new(
    SCREEN_WIDTH as f32 / 2.0 - 40.0,
    SCREEN_HEIGHT as f32 / 2.0 - 40.0,
    80.0,
    80.0,
  );
  let scroll_speed = 4.0;

  let mut hints = [
    Text::new("Use mouse wheel to move the cube up and down!", 20),
    Text::new("", 20),
  ];

  window.set_target_fps(60);

  while !window.should_close() {
    small_box.y -= Mouse::get_wheel_move() * scroll_speed;

    hints[1].set_content(&format!("Box position Y: {:03.0}", small_box.y));

    window.prepare();
    window.clear_background(RAYWHITE);

    small_box.draw(MAROON);

    hints[0].draw(10, 10, GRAY);
    hints[1].draw(10, 40, LIGHTGRAY);

    window.display();
  }
}
