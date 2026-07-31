use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - random values",
  );

  let mut rand_value = Utils::get_random_value(-8, 5);

  let mut frames_counter = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    frames_counter += 1;

    if ((frames_counter / 120) % 2) == 1 {
      rand_value = Utils::get_random_value(-8, 5);
      frames_counter = 0;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("Every 2 seconds a new random value is generated:", 20).draw(130, 100, MAROON);

      Text::new(&format!("{}", rand_value), 80).draw(360, 180, LIGHTGRAY);
    });
  }
}
