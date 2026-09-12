use raylib_rl::prelude::*;

const MAX_TRAIL_LENGTH: usize = 30;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - mouse trail",
  );

  let mut trail_positions = [Vector2::zero(); MAX_TRAIL_LENGTH];

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse_position = Mouse::get_position();

    for i in (1..MAX_TRAIL_LENGTH).rev() {
      trail_positions[i] = trail_positions[i - 1];
    }

    trail_positions[0] = mouse_position;

    window.draw(|| {
      window.clear_background(BLACK);

      for i in 0..MAX_TRAIL_LENGTH {
        if trail_positions[i].x != 0.0 || trail_positions[i].y != 0.0 {
          let ratio = (MAX_TRAIL_LENGTH - i) as f32 / MAX_TRAIL_LENGTH as f32;

          let trail_color = SKYBLUE.fade(ratio * 0.5 + 0.5);

          let trail_radius = 15.0 * ratio;

          Circle::new(trail_positions[i], trail_radius).draw(trail_color);
        }
      }

      Circle::new(mouse_position, 15.0).draw(WHITE);

      Text::new("Move the mouse to see the trail effect!", 20).draw(
        10,
        SCREEN_HEIGHT - 30,
        LIGHTGRAY,
      );
    });
  }
}
