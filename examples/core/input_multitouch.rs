use raylib_rl::prelude::*;

const MAX_TOUCH_POINT: i32 = 10;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input multitouch",
  );

  let mut touch_positions = [Vector2::new(0.0, 0.0); MAX_TOUCH_POINT as usize];

  window.set_target_fps(60);

  let text = Text::with_all(
    "touch the screen at multiple locations to get multiple balls",
    Vector2::new(10.0, 10.0),
    20,
    DARKGRAY,
  );

  while !window.should_close() {
    let mut t_count = Touch::get_point_count();

    if t_count > MAX_TOUCH_POINT {
      t_count = MAX_TOUCH_POINT;
    }

    for i in 0..t_count {
      touch_positions[i as usize] = Touch::get_position(i);
    }

    window.prepare();
    window.clear_background(RAYWHITE);

    for i in 0..t_count as usize {
      if touch_positions[i].x > 0.0 && touch_positions[i].y > 0.0 {
        Circle::with_all(touch_positions[i], 34.0, ORANGE).draw();
        Text::with_all(
          &format!("{}", i),
          Vector2::new(touch_positions[i].x - 10.0, touch_positions[i].y - 70.0),
          40,
          BLACK,
        )
        .draw();
      }
    }

    text.draw();
    window.display();
  }
}
