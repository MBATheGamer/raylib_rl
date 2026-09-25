use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  Window::set_config_flags(&[ConfigFlags::MSAA4xHint]);

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - lines bezier",
  );

  let mut start_point = Vector2::new(30.0, 30.0);
  let mut end_point = Vector2::new(SCREEN_WIDTH as f32 - 30.0, SCREEN_HEIGHT as f32 - 30.0);
  let mut move_start_point = false;
  let mut move_end_point = false;

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse = Mouse::get_position();

    if Circle::new(start_point, 10.0).contains(mouse) && MouseButton::Left.is_down() {
      move_start_point = true;
    } else if Circle::new(end_point, 10.0).contains(mouse) && MouseButton::Left.is_down() {
      move_end_point = true;
    }

    if move_start_point {
      start_point = mouse;
      if MouseButton::Left.is_released() {
        move_start_point = false;
      }
    }

    if move_end_point {
      end_point = mouse;
      if MouseButton::Left.is_released() {
        move_end_point = false;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Text::new("MOVE START-END POINTS WITH MOUSE", 20).draw(15, 20, GRAY);

      Line::new(start_point, end_point).draw_bezier(4.0, BLUE);

      Circle::new(
        start_point,
        if Circle::new(start_point, 10.0).contains(mouse) {
          14.0
        } else {
          8.0
        },
      )
      .draw(if move_start_point { RED } else { BLUE });
      Circle::new(
        end_point,
        if Circle::new(end_point, 10.0).contains(mouse) {
          14.0
        } else {
          8.0
        },
      )
      .draw(if move_end_point { RED } else { BLUE });
    });
  }
}
