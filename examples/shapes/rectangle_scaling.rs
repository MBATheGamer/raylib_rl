use raylib_rl::prelude::*;

const MOUSE_SCALE_MARK_SIZE: i32 = 12;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - rectangle scaling",
  );

  let mut rec = Rectangle::new(100.0, 100.0, 200.0, 80.0);

  let mut mouse_scale_ready;
  let mut mouse_scale_mode = false;

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse_position = Mouse::get_position();

    if Rectangle::new(
      rec.x + rec.width - MOUSE_SCALE_MARK_SIZE as f32,
      rec.y + rec.height - MOUSE_SCALE_MARK_SIZE as f32,
      MOUSE_SCALE_MARK_SIZE as f32,
      MOUSE_SCALE_MARK_SIZE as f32,
    )
    .contains(mouse_position)
    {
      mouse_scale_ready = true;
      if MouseButton::Left.is_pressed() {
        mouse_scale_mode = true;
      }
    } else {
      mouse_scale_ready = false;
    }

    if mouse_scale_mode {
      mouse_scale_ready = true;

      rec.width = mouse_position.x - rec.x;
      rec.height = mouse_position.y - rec.y;

      if rec.width < MOUSE_SCALE_MARK_SIZE as f32 {
        rec.width = MOUSE_SCALE_MARK_SIZE as f32;
      }
      if rec.height < MOUSE_SCALE_MARK_SIZE as f32 {
        rec.height = MOUSE_SCALE_MARK_SIZE as f32;
      }

      if rec.width > (window.get_screen_width() as f32 - rec.x) {
        rec.width = window.get_screen_width() as f32 - rec.x;
      }
      if rec.height > (window.get_screen_height() as f32 - rec.y) {
        rec.height = window.get_screen_height() as f32 - rec.y;
      }

      if MouseButton::Left.is_released() {
        mouse_scale_mode = false;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("Scale rectangle dragging from bottom-right corner!", 20).draw(10, 10, GRAY);

      rec.draw(GREEN.fade(0.5));

      if mouse_scale_ready {
        rec.draw_border_ex(1.0, RED);
        Triangle::new(
          Vector2::new(
            rec.x + rec.width - MOUSE_SCALE_MARK_SIZE as f32,
            rec.y + rec.height,
          ),
          Vector2::new(rec.x + rec.width, rec.y + rec.height),
          Vector2::new(
            rec.x + rec.width,
            rec.y + rec.height - MOUSE_SCALE_MARK_SIZE as f32,
          ),
        )
        .draw(RED);
      }
    });
  }
}
