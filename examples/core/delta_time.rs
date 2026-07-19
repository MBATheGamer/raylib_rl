use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - delta time",
  );

  let mut current_fps = 60;

  const SPEED: f32 = 10.0;
  const CIRCLE_RADIUS: f32 = 32.0;

  let mut delta_circle = Circle::with_all(
    Vector2::new(0.0, SCREEN_HEIGHT as f32 / 3.0),
    CIRCLE_RADIUS,
    RED,
  );

  let mut frame_circle = Circle::with_all(
    Vector2::new(0.0, SCREEN_HEIGHT as f32 * (2.0 / 3.0)),
    CIRCLE_RADIUS,
    BLUE,
  );

  window.set_target_fps(current_fps);

  let mut hints = [
    Text::new("", 20),
    Text::new("", 20),
    Text::new(
      "Use the scroll wheel to change the fps limit, r to reset",
      20,
    ),
    Text::new("FUNC: x += window.get_frame_time() * speed", 20),
    Text::new("FUNC: x += speed", 20),
  ];

  while !window.should_close() {
    let mouse_wheel = Mouse::get_wheel_move();

    if mouse_wheel != 0.0 {
      current_fps += mouse_wheel as i32;

      if current_fps < 0 {
        current_fps = 0;
      }

      window.set_target_fps(current_fps);
    }

    delta_circle.mut_center().x += window.get_frame_time() * 6.0 * SPEED;
    frame_circle.mut_center().x += 0.1 * SPEED;

    if delta_circle.center().x > SCREEN_WIDTH as f32 {
      delta_circle.mut_center().x = 0.0;
    }

    if frame_circle.center().x > SCREEN_WIDTH as f32 {
      frame_circle.mut_center().x = 0.0;
    }

    if KeyboardKey::R.is_pressed() {
      delta_circle.mut_center().x = 0.0;
      frame_circle.mut_center().x = 0.0;
    }

    let fps_text_content = if current_fps <= 0 {
      format!("FPS: unlimited ({})", window.get_fps())
    } else {
      format!("FPS: {} (target: {})", window.get_fps(), current_fps)
    };

    hints[0].set_content(&fps_text_content);

    let frame_time_content = format!("Frame time: {:2.2}ms", window.get_frame_time());
    hints[1].set_content(&frame_time_content);

    window.prepare();
    window.clear_background(RAYWHITE);
    delta_circle.draw();
    frame_circle.draw();

    hints[0].draw(10, 10, DARKGRAY);
    hints[1].draw(10, 30, DARKGRAY);
    hints[2].draw(10, 50, DARKGRAY);
    hints[3].draw(10, 90, RED);
    hints[4].draw(10, 240, BLUE);

    window.display();
  }
}
