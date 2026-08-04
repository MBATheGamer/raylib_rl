use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - scissor test",
  );

  let mut scissor_area = Rectangle::new(0.0, 0.0, 300.0, 300.0);
  let mut scissor_mode = true;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::S.is_pressed() {
      scissor_mode = !scissor_mode;
    }

    scissor_area.x = Mouse::get_x() as f32 - scissor_area.width / 2.0;
    scissor_area.y = Mouse::get_y() as f32 - scissor_area.height / 2.0;

    window.draw(|| {
      window.clear_background(RAYWHITE);

      let rect = Rectangle::new(
        0.0,
        0.0,
        window.get_screen_width() as f32,
        window.get_screen_height() as f32,
      );
      let hint = Text::new("Move the mouse around to reveal this text!", 20);

      let scissor = Scissor::new(
        scissor_area.x as i32,
        scissor_area.y as i32,
        scissor_area.width as i32,
        scissor_area.height as i32,
      );
      if scissor_mode {
        scissor.draw_mode(|| {
          rect.draw(RED);
          hint.draw(190, 200, LIGHTGRAY);
        });
      } else {
        rect.draw(RED);
        hint.draw(190, 200, LIGHTGRAY);
      }

      scissor_area.draw_border_ex(1.0, BLACK);
      Text::new("Press S to toggle scissor test", 20).draw(10, 10, BLACK);
    });
  }
}
