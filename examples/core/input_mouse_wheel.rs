use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input mouse wheel",
  );

  let mut small_box = Rectangle::with_all(
    SCREEN_WIDTH as f32 / 2.0 - 40.0,
    SCREEN_HEIGHT as f32 / 2.0 - 40.0,
    80.0,
    80.0,
    MAROON,
  );
  let scroll_speed = 4.0;

  let mut hints = [
    Text::with_all(
      "Use mouse wheel to move the cube up and down!",
      10,
      10,
      20,
      GRAY,
    ),
    Text::with_all("", 10, 40, 20, LIGHTGRAY),
  ];

  let input = Input::new();

  window.set_target_fps(60);

  while !window.should_close() {
    small_box.y -= input.get_mouse_wheel_move() * scroll_speed;

    hints[1].set_content(&format!("Box position Y: {:03.0}", small_box.y));

    window.prepare();
    window.clear_background(RAYWHITE);

    small_box.draw();

    for hint in &hints {
      hint.draw();
    }

    window.display();
  }
}
